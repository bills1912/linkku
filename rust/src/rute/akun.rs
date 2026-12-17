use std::collections::HashMap;
use std::sync::Arc;

use axum::Json;
use axum::extract::{Query, State};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::App;
use crate::auth::{self, Klien};
use crate::error::{Galat, Hasil};
use crate::model::{Profil, Setelan, Tautan, Tema, User};
use crate::util;

pub fn user_baru(username: String, email: String, password_hash: String, nama: String) -> User {
    let kini = util::sekarang();
    let display_name = if nama.is_empty() { username.clone() } else { nama };
    User {
        id: util::uid(),
        username,
        email,
        password_hash,
        created_at: kini,
        profile: Profil { display_name, ..Default::default() },
        theme: Tema::default(),
        socials: vec![],
        settings: Setelan::default(),
        links: vec![
            Tautan {
                id: util::uid(),
                jenis: "header".into(),
                title: "Tautan Penting".into(),
                url: String::new(),
                visible: true,
                animation: None,
                thumb_emoji: None,
                thumb_image: None,
                clicks: None,
                created_at: kini,
                new_tab: None,
                schedule_start: None,
                schedule_end: None,
                lain: Default::default(),
            },
            Tautan {
                id: util::uid(),
                jenis: "link".into(),
                title: "Website BPS".into(),
                url: "https://www.bps.go.id/".into(),
                visible: true,
                animation: Some("none".into()),
                thumb_emoji: Some("📊".into()),
                thumb_image: None,
                clicks: Some(0),
                created_at: kini,
                new_tab: None,
                schedule_start: None,
                schedule_end: None,
                lain: Default::default(),
            },
        ],
        status: None,
        sv: None,
        lain: Default::default(),
    }
}

pub fn user_publik(u: &User) -> Value {
    let mut v = serde_json::to_value(u).unwrap_or_default();
    if let Some(obj) = v.as_object_mut() {
        obj.shift_remove("passwordHash");
    }
    v
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Daftar {
    username: Option<String>,
    email: Option<String>,
    password: Option<String>,
    code: Option<String>,
    display_name: Option<String>,
}

pub async fn daftar(State(app): State<Arc<App>>, klien: Klien, Json(b): Json<Daftar>) -> Hasil<(CookieJar, Json<Value>)> {
    auth::batasi(&app, &klien.ip, "/api/auth/register", 10, 15 * 60_000)?;
    let username = util::potong(&b.username.unwrap_or_default(), 30).to_lowercase();
    let email = util::potong(&b.email.unwrap_or_default(), 120).to_lowercase();
    let password = b.password.unwrap_or_default();

    let atur = app.db.baca(|db| auth::pengaturan_daftar(&app, db));
    if atur.pendaftaran == "tertutup" {
        return Err(Galat::new(403, "Pendaftaran sedang ditutup. Hubungi pengelola untuk dibuatkan akun."));
    }
    if atur.pendaftaran == "kode" && b.code.as_deref() != Some(atur.kode_undangan.as_str()) {
        return Err(Galat::new(400, "Kode undangan salah."));
    }
    if !util::username_sah(&username) {
        return Err(Galat::new(400, "Username 3–30 karakter: huruf kecil, angka, titik, minus, garis bawah."));
    }
    if !util::email_sah(&email) {
        return Err(Galat::new(400, "Email tidak valid."));
    }
    if password.chars().count() < 6 {
        return Err(Galat::new(400, "Kata sandi minimal 6 karakter."));
    }
    let cek_unik = |users: &[User]| -> Hasil<()> {
        if users.iter().any(|u| u.username == username) {
            return Err(Galat::new(409, "Username sudah dipakai."));
        }
        if users.iter().any(|u| u.email == email) {
            return Err(Galat::new(409, "Email sudah terdaftar."));
        }
        Ok(())
    };
    app.db.baca(|db| cek_unik(&db.users))?;

    let hash = auth::hash_sandi(password).await?;
    let nama = util::potong(&b.display_name.unwrap_or_default(), 60);

    let (cookie, publik) = app.db.ubah(|db| -> Hasil<_> {
        cek_unik(&db.users)?;
        let user = user_baru(username.clone(), email.clone(), hash, nama);
        let id = user.id.clone();
        let publik = user_publik(&user);
        db.users.push(user);
        let cookie = auth::buat_sesi(&app, db, &klien, &id, None)?;
        auth::catat_masuk(db, &klien, &username, "berhasil (daftar akun baru)");
        Ok((cookie, publik))
    })?;

    Ok((klien.jar.add(cookie), Json(json!({ "ok": true, "user": publik }))))
}

#[derive(Deserialize)]
pub struct Login {
    username: Option<String>,
    password: Option<String>,
}

pub async fn login(State(app): State<Arc<App>>, klien: Klien, Json(b): Json<Login>) -> Hasil<(CookieJar, Json<Value>)> {
    auth::batasi(&app, &klien.ip, "/api/auth/login", 20, 15 * 60_000)?;
    let id = util::potong(&b.username.unwrap_or_default(), 120).to_lowercase();

    let ditemukan = app.db.baca(|db| {
        db.users
            .iter()
            .find(|u| u.username == id || u.email == id)
            .map(|u| (u.id.clone(), u.username.clone(), u.password_hash.clone(), u.aktif()))
    });

    let cocok = match &ditemukan {
        Some((_, _, hash, _)) => auth::sandi_cocok(b.password.unwrap_or_default(), hash.clone()).await,
        None => false,
    };

    let Some((user_id, username, _, aktif)) = ditemukan.filter(|_| cocok) else {
        let ada = app.db.baca(|db| db.users.iter().any(|u| u.username == id || u.email == id));
        let hasil = if ada { "gagal: kata sandi salah" } else { "gagal: akun tidak dikenal" };
        let nama = if id.is_empty() { "(kosong)" } else { &id };
        app.db.ubah(|db| auth::catat_masuk(db, &klien, nama, hasil));
        return Err(Galat::new(401, "Username/email atau kata sandi salah."));
    };

    if !aktif {
        app.db.ubah(|db| auth::catat_masuk(db, &klien, &username, "ditolak: akun dinonaktifkan"));
        return Err(Galat::new(403, "Akun ini sedang dinonaktifkan. Hubungi pengelola."));
    }

    let cookie = app.db.ubah(|db| {
        let c = auth::buat_sesi(&app, db, &klien, &user_id, None);
        auth::catat_masuk(db, &klien, &username, "berhasil");
        c
    })?;
    Ok((klien.jar.add(cookie), Json(json!({ "ok": true }))))
}

pub async fn logout(State(app): State<Arc<App>>, klien: Klien) -> (CookieJar, Json<Value>) {
    if let Some(sid) = auth::sid_dari(&app, &klien.jar) {
        app.db.ubah(|db| {
            if let Some(s) = db.sessions.iter_mut().find(|s| s.id == sid && s.dicabut.is_none()) {
                s.dicabut = Some(util::sekarang());
            }
        });
    }
    (klien.jar.remove(auth::hapus_cookie()), Json(json!({ "ok": true })))
}

pub async fn username_tersedia(State(app): State<Arc<App>>, Query(q): Query<HashMap<String, String>>) -> Json<Value> {
    let u = util::potong(q.get("u").map(String::as_str).unwrap_or(""), 30).to_lowercase();
    let sah = util::username_sah(&u);
    let tersedia = sah && app.db.baca(|db| !db.users.iter().any(|x| x.username == u));
    Json(json!({ "valid": sah, "available": tersedia }))
}
