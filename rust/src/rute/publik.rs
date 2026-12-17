use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, LOCATION};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use serde_json::{Value, json};

use crate::App;
use crate::auth::{self, Klien};
use crate::kendali;
use crate::meta::{self, ANIMASI, FONT, PRESET};
use crate::model::Event;
use crate::render;
use crate::util;

type Kueri = Query<HashMap<String, String>>;

fn pratinjau(q: &HashMap<String, String>) -> bool {
    q.get("preview").is_some_and(|v| !v.is_empty())
}

pub fn alihkan(kode: StatusCode, ke: &str) -> Response {
    (kode, [(LOCATION, ke.to_string())]).into_response()
}

pub async fn meta(State(app): State<Arc<App>>, klien: Klien) -> Json<Value> {
    let p = app.db.baca(|db| auth::pengaturan_daftar(&app, db));
    Json(json!({
        "presets": *PRESET,
        "defaultTheme": meta::tema_bawaan_json(),
        "fonts": FONT,
        "socials": meta::sosial_json(),
        "animations": ANIMASI,
        "versi": app.cfg.versi,
        "needCode": p.pendaftaran == "kode",
        "registrationClosed": p.pendaftaran == "tertutup",
        "origin": klien.origin,
    }))
}

pub async fn sehat(State(app): State<Arc<App>>) -> Json<Value> {
    let jumlah = app.db.baca(|db| db.users.len());
    Json(json!({ "ok": true, "users": jumlah, "engine": "rust", "versi": app.cfg.versi }))
}

pub async fn favicon() -> Response {
    alihkan(StatusCode::MOVED_PERMANENTLY, "/static/logo.svg")
}

pub async fn master_belum_ada() -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({ "pesan": "API Master Admin belum tersedia di versi Rust." })),
    )
        .into_response()
}

fn gambar_qr(teks: &str) -> Option<Vec<u8>> {
    let kode = qrcode::QrCode::new(teks.as_bytes()).ok()?;
    let lebar = kode.width();
    let warna = kode.to_colors();
    let margin = 2;
    let total = lebar + margin * 2;
    let ukuran = 640u32;
    let img = image::GrayImage::from_fn(ukuran, ukuran, |x, y| {
        let mx = (x as usize * total / ukuran as usize) as isize - margin as isize;
        let my = (y as usize * total / ukuran as usize) as isize - margin as isize;
        let gelap = mx >= 0
            && my >= 0
            && (mx as usize) < lebar
            && (my as usize) < lebar
            && warna[my as usize * lebar + mx as usize] == qrcode::Color::Dark;
        image::Luma([if gelap { 0x11 } else { 0xff }])
    });
    let mut buf = Vec::new();
    img.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png).ok()?;
    Some(buf)
}

pub async fn qr(State(app): State<Arc<App>>, klien: Klien, Path(berkas): Path<String>, Query(q): Kueri) -> Response {
    let Some(nama) = berkas.strip_suffix(".png").map(str::to_lowercase) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let boleh = app.db.baca(|db| {
        db.users
            .iter()
            .find(|u| u.username == nama)
            .is_some_and(|u| kendali::aktif(db, "qr", &u.id))
    });
    if !boleh {
        return StatusCode::NOT_FOUND.into_response();
    }
    let alamat = format!("{}/{nama}", klien.origin);
    let Some(png) = tokio::task::spawn_blocking(move || gambar_qr(&alamat)).await.ok().flatten() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let mut h = HeaderMap::new();
    h.insert(CONTENT_TYPE, "image/png".parse().unwrap());
    if q.contains_key("dl") {
        h.insert(CONTENT_DISPOSITION, format!("attachment; filename=\"qr-{nama}.png\"").parse().unwrap());
    }
    (h, png).into_response()
}

pub async fn pergi(State(app): State<Arc<App>>, klien: Klien, Path((uid, lid)): Path<(String, String)>, Query(q): Kueri) -> Response {
    let catat = !pratinjau(&q) && !util::bot(&klien.ua);
    let tujuan = app.db.ubah(|db| {
        let user = db.user_mut(&uid)?;
        let link = user.links.iter_mut().find(|l| l.id == lid && !l.url.is_empty())?;
        let url = link.url.clone();
        if catat {
            link.clicks = Some(link.clicks.unwrap_or(0) + 1);
            let user_id = user.id.clone();
            db.tambah_event(Event { u: user_id, k: "c".into(), t: util::sekarang(), l: Some(lid.clone()), h: None, dv: None, r: None });
        }
        Some(url)
    });
    match tujuan {
        Some(url) => alihkan(StatusCode::FOUND, &url),
        None => alihkan(StatusCode::FOUND, "/"),
    }
}

pub async fn halaman(
    State(app): State<Arc<App>>,
    klien: Klien,
    headers: HeaderMap,
    Path(nama): Path<String>,
    Query(q): Kueri,
) -> Response {
    let nama = nama.to_lowercase().trim_start_matches('@').to_string();
    let lihat = pratinjau(&q);
    let hasil = app.db.baca(|db| {
        db.users
            .iter()
            .find(|u| u.username == nama && u.aktif())
            .map(|u| (u.id.clone(), render::profil(u, lihat, &klien.origin)))
    });
    let Some((user_id, html)) = hasil else {
        return (StatusCode::NOT_FOUND, Html(render::tidak_ditemukan(&nama))).into_response();
    };
    if !lihat && !util::bot(&klien.ua) {
        let ev = Event {
            u: user_id,
            k: "v".into(),
            t: util::sekarang(),
            l: None,
            h: Some(util::hash_pengunjung(&klien.ip, &util::user_agent(&headers), &app.jwt)),
            dv: Some(util::perangkat(&klien.ua).into()),
            r: Some(util::sumber(&headers)),
        };
        app.db.ubah(|db| db.tambah_event(ev));
    }
    ([(CACHE_CONTROL, "no-store")], Html(html)).into_response()
}
