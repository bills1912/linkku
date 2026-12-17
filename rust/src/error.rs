use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};

pub struct Galat {
    status: StatusCode,
    isi: Value,
}

pub type Hasil<T> = Result<T, Galat>;

impl Galat {
    pub fn new(kode: u16, pesan: &str) -> Galat {
        Galat {
            status: StatusCode::from_u16(kode).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            isi: json!({ "error": pesan }),
        }
    }

    pub fn dengan_isi(kode: u16, isi: Value) -> Galat {
        Galat {
            status: StatusCode::from_u16(kode).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            isi,
        }
    }

    pub fn server<E: std::fmt::Display>(e: E) -> Galat {
        eprintln!("{e}");
        Galat::new(500, "Terjadi kesalahan pada server.")
    }
}

impl IntoResponse for Galat {
    fn into_response(self) -> Response {
        (self.status, Json(self.isi)).into_response()
    }
}

pub fn belum_masuk() -> Galat {
    Galat::new(401, "Silakan masuk terlebih dahulu.")
}
