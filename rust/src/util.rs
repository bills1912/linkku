use std::net::SocketAddr;

use axum::http::HeaderMap;
use axum::http::header::{HOST, REFERER, USER_AGENT};
use serde_json::Value;
use sha2::{Digest, Sha256};

pub fn sekarang() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub fn acak_hex(byte: usize) -> String {
    let mut buf = vec![0u8; byte];
    rand::fill(&mut buf[..]);
    hex::encode(buf)
}

pub fn uid() -> String {
    acak_hex(6)
}

pub fn sha256_hex(isi: &[u8]) -> String {
    hex::encode(Sha256::digest(isi))
}

pub fn potong(s: &str, maks: usize) -> String {
    s.chars().take(maks).collect::<String>().trim().to_string()
}

pub fn teks(v: Option<&Value>, maks: usize) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => potong(s, maks),
        Some(lain) => potong(&lain.to_string(), maks),
    }
}

pub fn mentah(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(lain) => lain.to_string(),
    }
}

pub fn warna_sah(c: &str) -> bool {
    let hex = match c.strip_prefix('#') {
        Some(h) => h,
        None => return false,
    };
    (3..=8).contains(&hex.len()) && hex.chars().all(|ch| ch.is_ascii_hexdigit())
}

pub fn email_sah(e: &str) -> bool {
    let Some((depan, belakang)) = e.split_once('@') else {
        return false;
    };
    let tanpa_spasi = |s: &str| !s.is_empty() && !s.chars().any(|c| c.is_whitespace() || c == '@');
    let Some((domain, tld)) = belakang.rsplit_once('.') else {
        return false;
    };
    tanpa_spasi(depan) && tanpa_spasi(domain) && tanpa_spasi(tld)
}

const DICADANGKAN: [&str; 15] = [
    "admin", "api", "sso", "healthz", "login", "register", "go", "uploads", "static", "qr", "logout",
    "dashboard", "settings", "favicon.ico", "robots.txt",
];

pub fn username_sah(u: &str) -> bool {
    let panjang = u.chars().count();
    (3..=30).contains(&panjang)
        && u.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "._-".contains(c))
        && !DICADANGKAN.contains(&u)
}

fn header<'a>(h: &'a HeaderMap, nama: &str) -> Option<&'a str> {
    h.get(nama).and_then(|v| v.to_str().ok())
}

pub fn user_agent(h: &HeaderMap) -> String {
    header(h, USER_AGENT.as_str()).unwrap_or("").to_string()
}

pub fn ip_klien(h: &HeaderMap, alamat: SocketAddr) -> String {
    header(h, "x-forwarded-for")
        .and_then(|v| v.split(',').next())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| alamat.ip().to_string())
}

pub fn protokol(h: &HeaderMap) -> String {
    header(h, "x-forwarded-proto")
        .and_then(|v| v.split(',').next())
        .map(|v| v.trim().to_string())
        .unwrap_or_else(|| "http".into())
}

fn host(h: &HeaderMap) -> String {
    header(h, "x-forwarded-host")
        .or_else(|| header(h, HOST.as_str()))
        .unwrap_or("")
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

pub fn origin(h: &HeaderMap, public_url: &str) -> String {
    if !public_url.is_empty() {
        return public_url.to_string();
    }
    format!("{}://{}", protokol(h), host(h))
}

pub fn perangkat(ua: &str) -> &'static str {
    let ua = ua.to_lowercase();
    if ua.contains("ipad") || ua.contains("tablet") {
        "Tablet"
    } else if ["mobi", "android", "iphone"].iter().any(|k| ua.contains(k)) {
        "Ponsel"
    } else {
        "Desktop"
    }
}

pub fn bot(ua: &str) -> bool {
    let ua = ua.to_lowercase();
    ["bot", "crawl", "spider", "preview", "facebookexternalhit", "whatsapp", "telegram"]
        .iter()
        .any(|k| ua.contains(k))
}

pub fn sumber(h: &HeaderMap) -> String {
    let Some(r) = header(h, REFERER.as_str()) else {
        return "Langsung".into();
    };
    let Ok(url) = url::Url::parse(r) else {
        return "Langsung".into();
    };
    let nama = url.host_str().unwrap_or("").trim_start_matches("www.").to_string();
    let sendiri = host(h).split(':').next().unwrap_or("").to_string();
    if nama.is_empty() || nama == sendiri { "Langsung".into() } else { nama }
}

pub fn hash_pengunjung(ip: &str, ua: &str, rahasia: &str) -> String {
    let hari = chrono::Utc::now().format("%Y-%m-%d").to_string();
    sha256_hex(format!("{ip}{ua}{hari}{rahasia}").as_bytes())[..16].to_string()
}

pub fn iso(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .unwrap_or_default()
        .format("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string()
}

pub fn parse_waktu(s: &str) -> Option<i64> {
    if let Ok(t) = chrono::DateTime::parse_from_rfc3339(s) {
        return Some(t.timestamp_millis());
    }
    for pola in ["%Y-%m-%dT%H:%M", "%Y-%m-%dT%H:%M:%S", "%Y-%m-%d %H:%M"] {
        if let Ok(t) = chrono::NaiveDateTime::parse_from_str(s, pola) {
            return Some(t.and_utc().timestamp_millis());
        }
    }
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .ok()
        .map(|d| d.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn username() {
        assert!(username_sah("bill.zalukhu"));
        assert!(!username_sah("ab"));
        assert!(!username_sah("Admin"));
        assert!(!username_sah("admin"));
    }

    #[test]
    fn email_dan_warna() {
        assert!(email_sah("bill@bps.go.id"));
        assert!(!email_sah("bill@bps"));
        assert!(!email_sah("bil l@bps.go.id"));
        assert!(warna_sah("#fff") && warna_sah("#0b3d91") && !warna_sah("0b3d91") && !warna_sah("#zzz"));
    }

    #[test]
    fn waktu() {
        let t = parse_waktu("2026-12-17T03:00:00.000Z").unwrap();
        assert_eq!(iso(t), "2026-12-17T03:00:00.000Z");
        assert!(parse_waktu("bukan tanggal").is_none());
    }
}
