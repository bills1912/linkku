use std::sync::LazyLock;

use serde_json::{Map, Value, json};

use crate::model::Tema;

pub struct InfoSosial {
    pub kode: &'static str,
    pub label: &'static str,
    pub ikon: &'static str,
    pub contoh: &'static str,
}

pub const SOSIAL: [InfoSosial; 15] = [
    InfoSosial { kode: "instagram", label: "Instagram", ikon: "fa-brands fa-instagram", contoh: "https://instagram.com/username" },
    InfoSosial { kode: "whatsapp", label: "WhatsApp", ikon: "fa-brands fa-whatsapp", contoh: "081234567890" },
    InfoSosial { kode: "email", label: "Email", ikon: "fa-solid fa-envelope", contoh: "nama@bps.go.id" },
    InfoSosial { kode: "phone", label: "Telepon", ikon: "fa-solid fa-phone", contoh: "081234567890" },
    InfoSosial { kode: "website", label: "Website", ikon: "fa-solid fa-globe", contoh: "https://bps.go.id" },
    InfoSosial { kode: "linkedin", label: "LinkedIn", ikon: "fa-brands fa-linkedin", contoh: "https://linkedin.com/in/username" },
    InfoSosial { kode: "github", label: "GitHub", ikon: "fa-brands fa-github", contoh: "https://github.com/username" },
    InfoSosial { kode: "youtube", label: "YouTube", ikon: "fa-brands fa-youtube", contoh: "https://youtube.com/@channel" },
    InfoSosial { kode: "tiktok", label: "TikTok", ikon: "fa-brands fa-tiktok", contoh: "https://tiktok.com/@username" },
    InfoSosial { kode: "facebook", label: "Facebook", ikon: "fa-brands fa-facebook", contoh: "https://facebook.com/username" },
    InfoSosial { kode: "x", label: "X / Twitter", ikon: "fa-brands fa-x-twitter", contoh: "https://x.com/username" },
    InfoSosial { kode: "threads", label: "Threads", ikon: "fa-brands fa-threads", contoh: "https://threads.net/@username" },
    InfoSosial { kode: "telegram", label: "Telegram", ikon: "fa-brands fa-telegram", contoh: "https://t.me/username" },
    InfoSosial { kode: "spotify", label: "Spotify", ikon: "fa-brands fa-spotify", contoh: "https://open.spotify.com/..." },
    InfoSosial { kode: "drive", label: "Google Drive", ikon: "fa-brands fa-google-drive", contoh: "https://drive.google.com/..." },
];

pub fn sosial(kode: &str) -> Option<&'static InfoSosial> {
    SOSIAL.iter().find(|s| s.kode == kode)
}

pub const FONT: [&str; 12] = [
    "Inter", "Poppins", "Montserrat", "Roboto", "DM Sans", "Nunito", "Space Grotesk", "Lora",
    "Playfair Display", "Merriweather", "Quicksand", "Plus Jakarta Sans",
];

pub const ANIMASI: [&str; 5] = ["none", "shake", "pulse", "wobble", "glow"];

pub const ARAH_GRADIEN: [&str; 5] = ["to bottom", "to top", "to right", "to bottom right", "to bottom left"];

pub static PRESET: LazyLock<Value> = LazyLock::new(|| {
    json!({
        "default":  { "name": "Default", "bgType": "solid", "bgColor": "#f3f3f1", "btnFill": "soft", "btnShape": "pill", "btnColor": "#ffffff", "btnTextColor": "#111111", "textColor": "#111111", "font": "Inter" },
        "air":      { "name": "Air", "bgType": "solid", "bgColor": "#ffffff", "btnFill": "outline", "btnShape": "rounded", "btnColor": "#111111", "btnTextColor": "#111111", "textColor": "#111111", "font": "DM Sans" },
        "bps":      { "name": "BPS", "bgType": "gradient", "bgColor": "#0b3d91", "bgColor2": "#1e6fd9", "gradientDir": "to bottom", "btnFill": "fill", "btnShape": "rounded", "btnColor": "#f7941d", "btnTextColor": "#ffffff", "textColor": "#ffffff", "font": "Poppins" },
        "midnight": { "name": "Midnight", "bgType": "solid", "bgColor": "#0f172a", "btnFill": "fill", "btnShape": "pill", "btnColor": "#1e293b", "btnTextColor": "#f8fafc", "textColor": "#f8fafc", "font": "Inter" },
        "sunset":   { "name": "Sunset", "bgType": "gradient", "bgColor": "#ff7e5f", "bgColor2": "#feb47b", "gradientDir": "to bottom", "btnFill": "fill", "btnShape": "pill", "btnColor": "#ffffff", "btnTextColor": "#7a2e12", "textColor": "#ffffff", "font": "Poppins" },
        "ocean":    { "name": "Ocean", "bgType": "gradient", "bgColor": "#0ea5e9", "bgColor2": "#1e3a8a", "gradientDir": "to bottom right", "btnFill": "outline", "btnShape": "pill", "btnColor": "#ffffff", "btnTextColor": "#ffffff", "textColor": "#ffffff", "font": "Montserrat" },
        "forest":   { "name": "Hutan", "bgType": "solid", "bgColor": "#14532d", "btnFill": "fill", "btnShape": "rounded", "btnColor": "#bbf7d0", "btnTextColor": "#14532d", "textColor": "#ecfdf5", "font": "Nunito" },
        "lavender": { "name": "Lavender", "bgType": "gradient", "bgColor": "#e9d5ff", "bgColor2": "#fbcfe8", "gradientDir": "to bottom", "btnFill": "soft", "btnShape": "pill", "btnColor": "#ffffff", "btnTextColor": "#6b21a8", "textColor": "#3b0764", "font": "Nunito" },
        "kertas":   { "name": "Kertas", "bgType": "solid", "bgColor": "#fdf6e3", "btnFill": "hard", "btnShape": "square", "btnColor": "#ffffff", "btnTextColor": "#111111", "shadowColor": "#111111", "textColor": "#111111", "font": "Space Grotesk" },
        "noir":     { "name": "Noir", "bgType": "solid", "bgColor": "#000000", "btnFill": "outline", "btnShape": "square", "btnColor": "#ffffff", "btnTextColor": "#ffffff", "textColor": "#ffffff", "font": "Space Grotesk" },
        "mint":     { "name": "Mint", "bgType": "solid", "bgColor": "#d1fae5", "btnFill": "hard", "btnShape": "rounded", "btnColor": "#ffffff", "btnTextColor": "#064e3b", "shadowColor": "#064e3b", "textColor": "#064e3b", "font": "DM Sans" },
        "neon":     { "name": "Neon", "bgType": "gradient", "bgColor": "#111827", "bgColor2": "#4c1d95", "gradientDir": "to bottom", "btnFill": "fill", "btnShape": "pill", "btnColor": "#a3e635", "btnTextColor": "#111827", "textColor": "#f5f3ff", "font": "Montserrat" },
        "elegan":   { "name": "Elegan", "bgType": "solid", "bgColor": "#f5f0e8", "btnFill": "fill", "btnShape": "square", "btnColor": "#2b2b2b", "btnTextColor": "#f5f0e8", "textColor": "#2b2b2b", "font": "Playfair Display" },
        "sakura":   { "name": "Sakura", "bgType": "solid", "bgColor": "#fff1f2", "btnFill": "soft", "btnShape": "rounded", "btnColor": "#fda4af", "btnTextColor": "#881337", "textColor": "#881337", "font": "Lora" }
    })
});

pub fn sosial_json() -> Value {
    let mut peta = Map::new();
    for s in &SOSIAL {
        peta.insert(s.kode.into(), json!({ "label": s.label, "icon": s.ikon, "ph": s.contoh }));
    }
    Value::Object(peta)
}

pub fn tema_bawaan_json() -> Value {
    serde_json::to_value(Tema::default()).unwrap()
}

pub fn normalisasi_url(masukan: &str) -> String {
    let v = masukan.trim();
    if v.is_empty() {
        return String::new();
    }
    let kecil = v.to_lowercase();
    if ["javascript:", "data:", "vbscript:", "file:"].iter().any(|s| kecil.starts_with(s)) {
        return String::new();
    }
    if ["mailto:", "tel:", "sms:", "whatsapp:"].iter().any(|s| kecil.starts_with(s)) {
        return v.to_string();
    }
    let lengkap = if kecil.starts_with("http://") || kecil.starts_with("https://") {
        v.to_string()
    } else {
        format!("https://{v}")
    };
    url::Url::parse(&lengkap).map(|u| u.to_string()).unwrap_or_default()
}

fn normalisasi_telepon(v: &str) -> String {
    let angka: String = v.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
    let angka = angka.trim_start_matches('+');
    match angka.strip_prefix('0') {
        Some(sisa) => format!("62{sisa}"),
        None => angka.to_string(),
    }
}

pub fn href_sosial(jenis: &str, nilai: &str) -> String {
    let v = nilai.trim();
    if v.is_empty() {
        return String::new();
    }
    match jenis {
        "email" => format!("mailto:{}", v.trim_start_matches("mailto:")),
        "phone" => format!("tel:+{}", normalisasi_telepon(v.trim_start_matches("tel:"))),
        "whatsapp" => {
            let kecil = v.to_lowercase();
            if kecil.starts_with("http://") || kecil.starts_with("https://") {
                v.to_string()
            } else {
                format!("https://wa.me/{}", normalisasi_telepon(v))
            }
        }
        _ => normalisasi_url(v),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn url() {
        assert_eq!(normalisasi_url("bps.go.id"), "https://bps.go.id/");
        assert_eq!(normalisasi_url("javascript:alert(1)"), "");
        assert_eq!(normalisasi_url("mailto:a@b.id"), "mailto:a@b.id");
    }

    #[test]
    fn sosial() {
        assert_eq!(href_sosial("whatsapp", "0812-3456"), "https://wa.me/628123456");
        assert_eq!(href_sosial("phone", "+62812"), "tel:+62812");
    }
}
