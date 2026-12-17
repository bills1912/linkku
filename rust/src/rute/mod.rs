mod akun;
mod analitik;
mod publik;
mod saya;
mod tautan;
mod unggah;

use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::routing::{any, get, post, put};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeader;

use crate::App;

fn statis(dir: impl AsRef<Path>, detik: u32) -> SetResponseHeader<ServeDir, HeaderValue> {
    let nilai = HeaderValue::from_str(&format!("public, max-age={detik}")).unwrap();
    SetResponseHeader::overriding(ServeDir::new(dir), CACHE_CONTROL, nilai)
}

pub fn router(app: Arc<App>) -> Router {
    let publik = app.cfg.publik();
    let vendor = app.cfg.vendor();
    let jam = 3600;
    let minggu = 7 * 86_400;

    Router::new()
        .route("/api/meta", get(publik::meta))
        .route("/api/auth/register", post(akun::daftar))
        .route("/api/auth/login", post(akun::login))
        .route("/api/auth/logout", post(akun::logout))
        .route("/api/username-available", get(akun::username_tersedia))
        .route("/api/me", get(saya::saya).delete(saya::hapus_akun))
        .route("/api/me/profile", put(saya::profil))
        .route("/api/me/avatar", post(saya::unggah_avatar).delete(saya::hapus_avatar))
        .route("/api/me/theme", put(saya::tema))
        .route("/api/me/bg-image", post(saya::gambar_latar))
        .route("/api/me/socials", put(saya::sosial))
        .route("/api/me/settings", put(saya::setelan))
        .route("/api/me/account", put(saya::akun))
        .route("/api/me/password", put(saya::sandi))
        .route("/api/me/links", post(tautan::tambah))
        .route("/api/me/links/reorder", put(tautan::urutkan))
        .route("/api/me/links/{id}", put(tautan::ubah).delete(tautan::hapus))
        .route("/api/me/links/{id}/duplicate", post(tautan::duplikat))
        .route("/api/me/links/{id}/thumb", post(tautan::unggah_thumb).delete(tautan::hapus_thumb))
        .route("/api/me/analytics", get(analitik::analitik))
        .route("/api/master/{*sisa}", any(publik::master_belum_ada))
        .route("/api/sso/{token}", any(publik::master_belum_ada))
        .route("/qr/{berkas}", get(publik::qr))
        .route("/go/{uid}/{lid}", get(publik::pergi))
        .route("/healthz", get(publik::sehat))
        .route("/favicon.ico", get(publik::favicon))
        .route_service("/", ServeFile::new(publik.join("index.html")))
        .route_service("/admin", ServeFile::new(publik.join("admin.html")))
        .route("/{username}", get(publik::halaman))
        .nest_service("/static", statis(&publik, jam))
        .nest_service("/vendor/sortable", statis(vendor.join("sortablejs"), minggu))
        .nest_service("/vendor/chartjs", statis(vendor.join("chart.js/dist"), minggu))
        .nest_service("/vendor/fa", statis(vendor.join("@fortawesome/fontawesome-free"), minggu))
        .nest_service("/uploads", statis(&app.db.upload_dir, minggu))
        .layer(DefaultBodyLimit::max(5 * 1024 * 1024))
        .with_state(app)
}
