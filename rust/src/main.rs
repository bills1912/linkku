mod auth;
mod config;
mod db;
mod error;
mod kendali;
mod meta;
mod model;
mod render;
mod rute;
mod util;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use config::Config;
use db::Store;

pub struct App {
    pub cfg: Config,
    pub db: Arc<Store>,
    pub jwt: String,
    pub hits: Mutex<HashMap<String, Vec<i64>>>,
}

async fn tunggu_berhenti() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            s.recv().await;
        }
    };
    tokio::select! {
        _ = ctrl_c => {},
        _ = term => {},
    }
}

#[tokio::main]
async fn main() {
    let cfg = Config::dari_env();
    let db = Store::buka(&cfg.data_dir).unwrap_or_else(|e| {
        eprintln!("Gagal membuka data di {}: {e}", cfg.data_dir.display());
        std::process::exit(1);
    });
    db.jalankan_penyimpan();

    let jwt = cfg.jwt_env.clone().unwrap_or_else(|| db.baca(|d| d.meta.secret.clone()));
    let port = cfg.port;
    let app = Arc::new(App { cfg, db: Arc::clone(&db), jwt, hits: Mutex::new(HashMap::new()) });

    let alamat = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(alamat).await.unwrap_or_else(|e| {
        eprintln!("Port {port} tidak bisa dipakai: {e}");
        std::process::exit(1);
    });

    let publik = if app.cfg.public_url.is_empty() { String::new() } else { format!(" — {}", app.cfg.public_url) };
    println!("Linkku (Rust {}) berjalan di port {port}{publik}", app.cfg.versi);
    if let Ok(domain) = std::env::var("RAILWAY_PUBLIC_DOMAIN") {
        println!("Domain Railway: https://{domain}");
    }
    println!("Folder data: {}", db.data_dir.display());
    if std::env::var("RAILWAY_ENVIRONMENT").is_ok()
        && std::env::var("RAILWAY_VOLUME_MOUNT_PATH").is_err()
        && std::env::var("DATA_DIR").is_err()
    {
        eprintln!("⚠️  PERINGATAN: Volume Railway belum dipasang — data akan HILANG setiap deploy ulang. Pasang Volume dengan mount path /data.");
    }
    if app.cfg.kode_daftar.is_empty() {
        eprintln!("⚠️  REGISTRATION_CODE kosong — siapa pun bisa mendaftar.");
    }

    let layanan = rute::router(app).into_make_service_with_connect_info::<SocketAddr>();
    if let Err(e) = axum::serve(listener, layanan).with_graceful_shutdown(tunggu_berhenti()).await {
        eprintln!("Server berhenti karena galat: {e}");
    }

    match db.tulis_sekarang() {
        Ok(()) => println!("Data tersimpan. Sampai jumpa."),
        Err(e) => eprintln!("Gagal menyimpan data saat berhenti: {e}"),
    }
}
