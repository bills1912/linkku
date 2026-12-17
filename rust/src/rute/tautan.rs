use std::sync::Arc;

use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, State};
use serde_json::{Map, Value, json};

use super::saya::{Isi, benar, dengan_user};
use super::unggah::{hapus_berkas, terima_gambar};
use crate::App;
use crate::auth::Sesiku;
use crate::error::{Galat, Hasil};
use crate::meta::{ANIMASI, normalisasi_url};
use crate::model::Tautan;
use crate::util::{self, teks};

fn tidak_ada() -> Galat {
    Galat::new(404, "Tautan tidak ditemukan.")
}

fn ke_json(l: &Tautan) -> Json<Value> {
    Json(serde_json::to_value(l).unwrap())
}

fn terapkan(l: &mut Tautan, b: &Map<String, Value>) {
    if b.contains_key("title") {
        l.title = teks(b.get("title"), 120);
    }
    if b.contains_key("url") && !l.header() {
        l.url = normalisasi_url(&util::mentah(b.get("url")));
    }
    if b.contains_key("visible") {
        l.visible = benar(b.get("visible"));
    }
    if b.contains_key("thumbEmoji") {
        l.thumb_emoji = Some(teks(b.get("thumbEmoji"), 8));
    }
    if let Some(a) = b.get("animation").and_then(Value::as_str).filter(|a| ANIMASI.contains(a)) {
        l.animation = Some(a.to_string());
    }
    if b.contains_key("newTab") {
        l.new_tab = Some(benar(b.get("newTab")));
    }
    for (k, tujuan) in [("scheduleStart", &mut l.schedule_start), ("scheduleEnd", &mut l.schedule_end)] {
        if b.contains_key(k) {
            let nilai = b.get(k).and_then(Value::as_str).and_then(util::parse_waktu);
            *tujuan = Some(nilai.map(util::iso).unwrap_or_default());
        }
    }
}

pub async fn tambah(State(app): State<Arc<App>>, s: Sesiku, Json(b): Isi) -> Hasil<Json<Value>> {
    dengan_user(&app, &s.id, |u| {
        if u.links.len() >= 200 {
            return Err(Galat::new(400, "Maksimal 200 tautan."));
        }
        let jenis = if b.get("type").and_then(Value::as_str) == Some("header") { "header" } else { "link" };
        let mut l = Tautan {
            id: util::uid(),
            jenis: jenis.into(),
            title: String::new(),
            url: String::new(),
            visible: true,
            animation: Some("none".into()),
            thumb_emoji: Some(String::new()),
            thumb_image: Some(String::new()),
            clicks: Some(0),
            created_at: util::sekarang(),
            new_tab: None,
            schedule_start: None,
            schedule_end: None,
            lain: Map::new(),
        };
        terapkan(&mut l, &b);
        if !l.header() && l.title.is_empty() && !l.url.is_empty() {
            if let Some(host) = url::Url::parse(&l.url).ok().and_then(|u| u.host_str().map(String::from)) {
                l.title = host.trim_start_matches("www.").to_string();
            }
        }
        if l.header() && l.title.is_empty() {
            l.title = "Judul Bagian".into();
        }
        let hasil = ke_json(&l);
        if b.get("position").and_then(Value::as_str) == Some("bottom") {
            u.links.push(l);
        } else {
            u.links.insert(0, l);
        }
        Ok(hasil)
    })
}

pub async fn urutkan(State(app): State<Arc<App>>, s: Sesiku, Json(b): Isi) -> Hasil<Json<Value>> {
    let ids: Vec<String> = b
        .get("ids")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_default();
    dengan_user(&app, &s.id, |u| {
        let mut sisa = std::mem::take(&mut u.links);
        let mut urut = Vec::with_capacity(sisa.len());
        for id in &ids {
            if let Some(i) = sisa.iter().position(|l| &l.id == id) {
                urut.push(sisa.remove(i));
            }
        }
        urut.append(&mut sisa);
        u.links = urut;
        Ok(Json(json!({ "ok": true })))
    })
}

pub async fn ubah(State(app): State<Arc<App>>, s: Sesiku, Path(id): Path<String>, Json(b): Isi) -> Hasil<Json<Value>> {
    dengan_user(&app, &s.id, |u| {
        let l = u.links.iter_mut().find(|l| l.id == id).ok_or_else(tidak_ada)?;
        terapkan(l, &b);
        Ok(ke_json(l))
    })
}

pub async fn duplikat(State(app): State<Arc<App>>, s: Sesiku, Path(id): Path<String>) -> Hasil<Json<Value>> {
    dengan_user(&app, &s.id, |u| {
        let i = u.links.iter().position(|l| l.id == id).ok_or_else(tidak_ada)?;
        let mut salinan = u.links[i].clone();
        salinan.id = util::uid();
        salinan.title = format!("{} (salinan)", salinan.title);
        salinan.thumb_image = Some(String::new());
        salinan.clicks = Some(0);
        salinan.created_at = util::sekarang();
        let hasil = ke_json(&salinan);
        u.links.insert(i + 1, salinan);
        Ok(hasil)
    })
}

pub async fn unggah_thumb(
    State(app): State<Arc<App>>,
    s: Sesiku,
    Path(id): Path<String>,
    mp: Result<Multipart, MultipartRejection>,
) -> Hasil<Json<Value>> {
    let gagal = || Galat::new(400, "Gagal mengunggah thumbnail.");
    let ada = app.db.baca(|db| db.user(&s.id).is_some_and(|u| u.links.iter().any(|l| l.id == id)));
    if !ada {
        return Err(gagal());
    }
    let url = terima_gambar(&app, &s.id, mp).await?.ok_or_else(gagal)?;
    dengan_user(&app, &s.id, |u| {
        let l = u.links.iter_mut().find(|l| l.id == id).ok_or_else(gagal)?;
        hapus_berkas(&app, l.thumb_image.as_deref());
        l.thumb_image = Some(url);
        l.thumb_emoji = Some(String::new());
        Ok(ke_json(l))
    })
}

pub async fn hapus_thumb(State(app): State<Arc<App>>, s: Sesiku, Path(id): Path<String>) -> Hasil<Json<Value>> {
    dengan_user(&app, &s.id, |u| {
        let l = u.links.iter_mut().find(|l| l.id == id).ok_or_else(tidak_ada)?;
        hapus_berkas(&app, l.thumb_image.as_deref());
        l.thumb_image = Some(String::new());
        l.thumb_emoji = Some(String::new());
        Ok(ke_json(l))
    })
}

pub async fn hapus(State(app): State<Arc<App>>, s: Sesiku, Path(id): Path<String>) -> Hasil<Json<Value>> {
    dengan_user(&app, &s.id, |u| {
        if let Some(l) = u.links.iter().find(|l| l.id == id) {
            hapus_berkas(&app, l.thumb_image.as_deref());
        }
        u.links.retain(|l| l.id != id);
        Ok(Json(json!({ "ok": true })))
    })
}
