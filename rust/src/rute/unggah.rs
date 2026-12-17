use std::path::Path;

use axum::extract::Multipart;
use axum::extract::multipart::MultipartRejection;

use crate::App;
use crate::error::{Galat, Hasil};
use crate::util;

const MAKS_BYTE: usize = 4 * 1024 * 1024;

fn ekstensi(mime: &str) -> Option<&'static str> {
    match mime {
        "image/png" => Some(".png"),
        "image/jpeg" => Some(".jpg"),
        "image/webp" => Some(".webp"),
        "image/gif" => Some(".gif"),
        _ => None,
    }
}

fn terlalu_besar() -> Galat {
    Galat::new(413, "Ukuran file maksimal 4 MB.")
}

pub async fn terima_gambar(app: &App, user_id: &str, mp: Result<Multipart, MultipartRejection>) -> Hasil<Option<String>> {
    let Ok(mut mp) = mp else {
        return Ok(None);
    };
    while let Some(field) = mp.next_field().await.map_err(|_| terlalu_besar())? {
        if field.name() != Some("file") {
            continue;
        }
        let Some(ext) = field.content_type().and_then(ekstensi) else {
            return Ok(None);
        };
        let isi = field.bytes().await.map_err(|_| terlalu_besar())?;
        if isi.len() > MAKS_BYTE {
            return Err(terlalu_besar());
        }
        let nama = format!("{user_id}-{}{ext}", util::uid());
        tokio::fs::write(app.db.upload_dir.join(&nama), &isi)
            .await
            .map_err(Galat::server)?;
        return Ok(Some(format!("/uploads/{nama}")));
    }
    Ok(None)
}

pub fn hapus_berkas(app: &App, url: Option<&str>) {
    let Some(url) = url.filter(|u| u.starts_with("/uploads/")) else {
        return;
    };
    let Some(nama) = Path::new(url).file_name() else {
        return;
    };
    let berkas = app.db.upload_dir.join(nama);
    tokio::spawn(async move {
        let _ = tokio::fs::remove_file(berkas).await;
    });
}
