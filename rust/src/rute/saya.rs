use std::sync::Arc;

use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, State};
use axum_extra::extract::cookie::CookieJar;
use serde_json::{Map, Value, json};

use super::akun::user_publik;
use super::unggah::{hapus_berkas, terima_gambar};
use crate::App;
use crate::auth::{self, Klien, Sesiku};
use crate::error::{Galat, Hasil, belum_masuk};
use crate::kendali;
use crate::meta::{self, ARAH_GRADIEN, FONT, PRESET};
use crate::model::{Sosial, Tema, User};
use crate::util::{self, teks};

pub type Isi = Json<Map<String, Value>>;

pub fn benar(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

fn str_dari<'a>(b: &'a Map<String, Value>, k: &str) -> &'a str {
    b.get(k).and_then(Value::as_str).unwrap_or("")
}

pub fn dengan_user<R>(app: &App, id: &str, f: impl FnOnce(&mut User) -> Hasil<R>) -> Hasil<R> {
    app.db.ubah(|db| {
        let user = db.user_mut(id).ok_or_else(belum_masuk)?;
        f(user)
    })
}

fn bukan_lewat_master(s: &Sesiku) -> Hasil<()> {
    if s.lewat.is_some() {
        return Err(Galat::new(
            403,
            "Sesi ini dibuka dari Master Admin. Kata sandi dan penghapusan akun hanya bisa dilakukan oleh pemilik akun.",
        ));
    }
    Ok(())
}

pub async fn saya(State(app): State<Arc<App>>, s: Sesiku) -> Hasil<Json<Value>> {
    app.db.baca(|db| {
        let user = db.user(&s.id).ok_or_else(belum_masuk)?;
        let mut v = user_publik(user);
        v["lewat"] = json!(s.lewat);
        v["fiturNonaktif"] = json!(kendali::nonaktif(db, &s.id));
        Ok(Json(v))
    })
}

pub async fn profil(State(app): State<Arc<App>>, s: Sesiku, Json(b): Isi) -> Hasil<Json<Value>> {
    dengan_user(&app, &s.id, |u| {
        if b.contains_key("displayName") {
            u.profile.display_name = teks(b.get("displayName"), 60);
        }
        if b.contains_key("bio") {
            u.profile.bio = teks(b.get("bio"), 160);
        }
        Ok(Json(serde_json::to_value(&u.profile).unwrap()))
    })
}

pub async fn unggah_avatar(State(app): State<Arc<App>>, s: Sesiku, mp: Result<Multipart, MultipartRejection>) -> Hasil<Json<Value>> {
    let url = terima_gambar(&app, &s.id, mp)
        .await?
        .ok_or_else(|| Galat::new(400, "File gambar tidak valid (PNG/JPG/WEBP/GIF, maks 4 MB)."))?;
    dengan_user(&app, &s.id, |u| {
        hapus_berkas(&app, Some(&u.profile.avatar));
        u.profile.avatar = url;
        Ok(Json(json!({ "avatar": u.profile.avatar })))
    })
}

pub async fn hapus_avatar(State(app): State<Arc<App>>, s: Sesiku) -> Hasil<Json<Value>> {
    dengan_user(&app, &s.id, |u| {
        hapus_berkas(&app, Some(&u.profile.avatar));
        u.profile.avatar.clear();
        Ok(Json(json!({ "ok": true })))
    })
}

fn tema_ke_json(t: &Tema) -> Value {
    serde_json::to_value(t).unwrap()
}

pub async fn tema(State(app): State<Arc<App>>, s: Sesiku, Json(b): Isi) -> Hasil<Json<Value>> {
    dengan_user(&app, &s.id, |u| {
        let mut t = tema_ke_json(&u.theme);

        if let Some(vals) = b.get("preset").and_then(Value::as_str).and_then(|p| PRESET.get(p).map(|v| (p, v))) {
            let (nama, nilai) = vals;
            let gambar = u.theme.bg_image.clone();
            for (k, v) in meta::tema_bawaan_json().as_object().unwrap() {
                t[k] = v.clone();
            }
            for (k, v) in nilai.as_object().unwrap() {
                if k != "name" {
                    t[k] = v.clone();
                }
            }
            t["preset"] = json!(nama);
            t["bgImage"] = json!(gambar);
            if t["bgType"] == "image" {
                t["bgType"] = json!("solid");
            }
        }

        for k in ["bgColor", "bgColor2", "btnColor", "btnTextColor", "shadowColor", "textColor"] {
            if util::warna_sah(str_dari(&b, k)) {
                t[k] = b[k].clone();
            }
        }
        let pilihan: [(&str, &[&str]); 5] = [
            ("bgType", &["solid", "gradient", "image"]),
            ("gradientDir", &ARAH_GRADIEN),
            ("btnFill", &["fill", "outline", "hard", "soft"]),
            ("btnShape", &["square", "rounded", "pill"]),
            ("font", &FONT),
        ];
        for (k, sah) in pilihan {
            if sah.contains(&str_dari(&b, k)) {
                t[k] = b[k].clone();
            }
        }
        if benar(b.get("custom")) {
            t["preset"] = json!("custom");
        }

        u.theme = serde_json::from_value(t).map_err(Galat::server)?;
        Ok(Json(tema_ke_json(&u.theme)))
    })
}

pub async fn gambar_latar(State(app): State<Arc<App>>, s: Sesiku, mp: Result<Multipart, MultipartRejection>) -> Hasil<Json<Value>> {
    let url = terima_gambar(&app, &s.id, mp)
        .await?
        .ok_or_else(|| Galat::new(400, "File gambar tidak valid."))?;
    dengan_user(&app, &s.id, |u| {
        hapus_berkas(&app, Some(&u.theme.bg_image));
        u.theme.bg_image = url;
        u.theme.bg_type = "image".into();
        u.theme.preset = "custom".into();
        Ok(Json(tema_ke_json(&u.theme)))
    })
}

pub async fn sosial(State(app): State<Arc<App>>, s: Sesiku, Json(b): Isi) -> Hasil<Json<Value>> {
    let daftar: Vec<Sosial> = b
        .get("socials")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|x| {
                    let jenis = x.get("type")?.as_str()?;
                    meta::sosial(jenis)?;
                    Some(Sosial { jenis: jenis.to_string(), value: teks(x.get("value"), 300) })
                })
                .take(20)
                .collect()
        })
        .unwrap_or_default();
    dengan_user(&app, &s.id, |u| {
        u.socials = daftar;
        Ok(Json(json!(u.socials)))
    })
}

pub async fn setelan(State(app): State<Arc<App>>, s: Sesiku, Json(b): Isi) -> Hasil<Json<Value>> {
    dengan_user(&app, &s.id, |u| {
        let st = &mut u.settings;
        let posisi = str_dari(&b, "socialPosition");
        if posisi == "top" || posisi == "bottom" {
            st.social_position = posisi.to_string();
        }
        if b.contains_key("seoTitle") {
            st.seo_title = teks(b.get("seoTitle"), 70);
        }
        if b.contains_key("seoDesc") {
            st.seo_desc = teks(b.get("seoDesc"), 160);
        }
        if b.contains_key("hideFromSearch") {
            st.hide_from_search = benar(b.get("hideFromSearch"));
        }
        Ok(Json(serde_json::to_value(&*st).unwrap()))
    })
}

pub async fn akun(State(app): State<Arc<App>>, s: Sesiku, Json(b): Isi) -> Hasil<Json<Value>> {
    app.db.ubah(|db| {
        if b.contains_key("username") {
            let baru = teks(b.get("username"), 30).to_lowercase();
            if !util::username_sah(&baru) {
                return Err(Galat::new(400, "Username tidak valid."));
            }
            if db.users.iter().any(|x| x.username == baru && x.id != s.id) {
                return Err(Galat::new(409, "Username sudah dipakai."));
            }
            db.user_mut(&s.id).ok_or_else(belum_masuk)?.username = baru;
        }
        if b.contains_key("email") {
            let baru = teks(b.get("email"), 120).to_lowercase();
            if !util::email_sah(&baru) {
                return Err(Galat::new(400, "Email tidak valid."));
            }
            if db.users.iter().any(|x| x.email == baru && x.id != s.id) {
                return Err(Galat::new(409, "Email sudah terdaftar."));
            }
            db.user_mut(&s.id).ok_or_else(belum_masuk)?.email = baru;
        }
        let user = db.user(&s.id).ok_or_else(belum_masuk)?;
        Ok(Json(user_publik(user)))
    })
}

fn hash_milik(app: &App, id: &str) -> Hasil<String> {
    app.db.baca(|db| db.user(id).map(|u| u.password_hash.clone()).ok_or_else(belum_masuk))
}

pub async fn sandi(State(app): State<Arc<App>>, s: Sesiku, Json(b): Isi) -> Hasil<Json<Value>> {
    bukan_lewat_master(&s)?;
    let hash = hash_milik(&app, &s.id)?;
    if !auth::sandi_cocok(util::mentah(b.get("current")), hash).await {
        return Err(Galat::new(400, "Kata sandi saat ini salah."));
    }
    let baru = b.get("next").and_then(Value::as_str).unwrap_or("").to_string();
    if baru.chars().count() < 6 {
        return Err(Galat::new(400, "Kata sandi baru minimal 6 karakter."));
    }
    let hash_baru = auth::hash_sandi(baru).await?;
    dengan_user(&app, &s.id, |u| {
        u.password_hash = hash_baru;
        Ok(Json(json!({ "ok": true })))
    })
}

pub fn hapus_akun_pengguna(app: &App, id: &str) {
    app.db.ubah(|db| {
        if let Some(u) = db.user(id) {
            hapus_berkas(app, Some(&u.profile.avatar));
            hapus_berkas(app, Some(&u.theme.bg_image));
            for l in &u.links {
                hapus_berkas(app, l.thumb_image.as_deref());
            }
        }
        db.users.retain(|x| x.id != id);
        db.events.retain(|e| e.u != id);
        db.sessions.retain(|x| x.u != id);
    });
}

pub async fn hapus_akun(State(app): State<Arc<App>>, s: Sesiku, klien: Klien, Json(b): Isi) -> Hasil<(CookieJar, Json<Value>)> {
    bukan_lewat_master(&s)?;
    let hash = hash_milik(&app, &s.id)?;
    if !auth::sandi_cocok(util::mentah(b.get("password")), hash).await {
        return Err(Galat::new(400, "Kata sandi salah."));
    }
    hapus_akun_pengguna(&app, &s.id);
    Ok((klien.jar.remove(auth::hapus_cookie()), Json(json!({ "ok": true }))))
}
