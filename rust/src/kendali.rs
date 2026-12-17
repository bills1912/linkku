use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};

use crate::model::{AturFitur, Db};

pub struct Fitur {
    pub kode: &'static str,
    pub nama: &'static str,
    rute: Vec<(&'static str, Regex)>,
}

fn fitur(kode: &'static str, nama: &'static str, rute: &[(&'static str, &str)]) -> Fitur {
    Fitur {
        kode,
        nama,
        rute: rute.iter().map(|(m, pola)| (*m, Regex::new(pola).unwrap())).collect(),
    }
}

pub static KATALOG: LazyLock<Vec<Fitur>> = LazyLock::new(|| {
    vec![
        fitur("avatar", "Foto profil", &[("UBAH", r"^/api/me/avatar$")]),
        fitur("sosial", "Ikon media sosial", &[("UBAH", r"^/api/me/socials$")]),
        fitur("tema", "Ubah tema, warna, tombol & font", &[("UBAH", r"^/api/me/theme$")]),
        fitur("latar_gambar", "Gambar latar halaman", &[("UBAH", r"^/api/me/bg-image$")]),
        fitur("gambar_tautan", "Gambar (thumbnail) tautan", &[("UBAH", r"^/api/me/links/[^/]+/thumb$")]),
        fitur("duplikat", "Duplikat tautan", &[("POST", r"^/api/me/links/[^/]+/duplicate$")]),
        fitur("qr", "Kode QR halaman", &[]),
        fitur("analitik", "Analitik kunjungan & klik", &[("GET", r"^/api/me/analytics$")]),
        fitur("ubah_akun", "Ubah username & email", &[("PUT", r"^/api/me/account$")]),
        fitur("hapus_akun", "Hapus akun sendiri", &[("DELETE", r"^/api/me$")]),
    ]
});

fn teks_id(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        lain => lain.to_string(),
    }
}

fn aktif_untuk(atur: Option<&AturFitur>, pengguna_id: &str) -> bool {
    let Some(a) = atur else {
        return true;
    };
    let mut terbaik = -1;
    let mut hasil = a.aktif;
    for p in &a.pengecualian {
        let cocok = p.satker_id.is_none()
            && p.peran.as_deref().unwrap_or("").is_empty()
            && p.pengguna_id.as_ref().is_none_or(|id| teks_id(id) == pengguna_id);
        if !cocok {
            continue;
        }
        let skor = if p.pengguna_id.is_some() { 4 } else { 0 };
        if skor > terbaik {
            terbaik = skor;
            hasil = p.aktif;
        } else if skor == terbaik && !p.aktif {
            hasil = false;
        }
    }
    hasil
}

pub fn aktif(db: &Db, kode: &str, pengguna_id: &str) -> bool {
    let atur = db.meta.kendali_fitur.as_ref().and_then(|k| k.get(kode));
    aktif_untuk(atur, pengguna_id)
}

pub fn nonaktif(db: &Db, pengguna_id: &str) -> Vec<&'static str> {
    KATALOG
        .iter()
        .filter(|f| !aktif(db, f.kode, pengguna_id))
        .map(|f| f.kode)
        .collect()
}

pub fn periksa(db: &Db, metode: &str, path: &str, pengguna_id: &str) -> Option<Value> {
    let m = metode.to_uppercase();
    let f = KATALOG.iter().find(|f| {
        f.rute.iter().any(|(mm, pola)| {
            (*mm == "*" || *mm == m || (*mm == "UBAH" && m != "GET" && m != "HEAD")) && pola.is_match(path)
        })
    })?;
    if aktif(db, f.kode, pengguna_id) {
        return None;
    }
    let pesan = format!("Fitur \"{}\" sedang dinonaktifkan untuk akun Anda oleh pengelola (Master Admin).", f.nama);
    Some(json!({ "pesan": pesan, "kode": "FITUR_NONAKTIF", "fitur": f.kode, "error": pesan }))
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::model::Pengecualian;

    fn atur(aktif: bool, pengecualian: Vec<(bool, &str)>) -> AturFitur {
        AturFitur {
            aktif,
            pengecualian: pengecualian
                .into_iter()
                .map(|(a, id)| Pengecualian { aktif: a, satker_id: None, peran: None, pengguna_id: Some(json!(id)), label: None })
                .collect(),
        }
    }

    #[test]
    fn pengecualian_paling_khusus_menang() {
        let a = atur(false, vec![(true, "u1")]);
        assert!(aktif_untuk(Some(&a), "u1"));
        assert!(!aktif_untuk(Some(&a), "u2"));
        assert!(aktif_untuk(None, "u2"));
    }
}
