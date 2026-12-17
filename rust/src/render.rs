use crate::meta::{self, ARAH_GRADIEN};
use crate::model::{Tautan, Tema, User};
use crate::util;

pub fn esc(s: &str) -> String {
    let mut hasil = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => hasil.push_str("&amp;"),
            '<' => hasil.push_str("&lt;"),
            '>' => hasil.push_str("&gt;"),
            '"' => hasil.push_str("&quot;"),
            '\'' => hasil.push_str("&#39;"),
            _ => hasil.push(c),
        }
    }
    hasil
}

fn warna<'a>(c: &'a str, cadangan: &'a str) -> &'a str {
    if util::warna_sah(c) { c } else { cadangan }
}

pub fn tayang(l: &Tautan, kini: i64) -> bool {
    if !l.visible || (!l.header() && l.url.is_empty()) {
        return false;
    }
    let lewat = |s: &Option<String>| s.as_deref().filter(|v| !v.is_empty()).and_then(util::parse_waktu);
    if lewat(&l.schedule_start).is_some_and(|mulai| kini < mulai) {
        return false;
    }
    if lewat(&l.schedule_end).is_some_and(|akhir| kini > akhir) {
        return false;
    }
    true
}

fn inisial(nama: &str) -> String {
    let hasil: String = nama
        .split_whitespace()
        .take(2)
        .filter_map(|w| w.chars().next())
        .collect::<String>()
        .to_uppercase();
    if hasil.is_empty() { "?".into() } else { hasil }
}

fn css_tema(t: &Tema) -> String {
    let bg1 = warna(&t.bg_color, "#f3f3f1");
    let bg2 = warna(&t.bg_color2, "#c7d2fe");
    let arah = if ARAH_GRADIEN.contains(&t.gradient_dir.as_str()) { t.gradient_dir.as_str() } else { "to bottom" };
    let latar = match t.bg_type.as_str() {
        "gradient" => format!("linear-gradient({arah}, {bg1}, {bg2})"),
        "image" if t.bg_image.starts_with("/uploads/") => format!("{bg1} url(\"{}\") center/cover no-repeat", t.bg_image),
        _ => bg1.to_string(),
    };

    let tombol = warna(&t.btn_color, "#ffffff");
    let teks_tombol = warna(&t.btn_text_color, "#111111");
    let bayangan = warna(&t.shadow_color, "#000000");
    let sudut = match t.btn_shape.as_str() {
        "square" => "0px",
        "rounded" => "12px",
        _ => "999px",
    };
    let css_tombol = match t.btn_fill.as_str() {
        "outline" => format!("background:transparent;color:{teks_tombol};border:2px solid {tombol};"),
        "hard" => format!("background:{tombol};color:{teks_tombol};border:2px solid {bayangan};box-shadow:4px 4px 0 {bayangan};"),
        "soft" => format!("background:{tombol};color:{teks_tombol};border:2px solid transparent;box-shadow:0 4px 14px rgba(0,0,0,.12);"),
        _ => format!("background:{tombol};color:{teks_tombol};border:2px solid {tombol};"),
    };
    let geser = if t.btn_fill == "hard" { "translate(-2px,-2px)" } else { "scale(1.02)" };
    let isi_hover = if t.btn_fill == "outline" { format!("background:{tombol};color:{bg1};") } else { String::new() };
    let sudut_bagikan = if sudut == "0px" { "0" } else { "999px" };
    let teks = warna(&t.text_color, "#111");
    let font = esc(&t.font);

    format!(
        "
  :root{{--text:{teks};--btn:{tombol};--btn-text:{teks_tombol};--radius:{sudut};--font:'{font}',system-ui,sans-serif}}
  .bg{{background:{latar}}}
  .lk{{{css_tombol}border-radius:var(--radius)}}
  .lk:hover{{transform:{geser};{isi_hover}}}
  .share-btn,.modal-card .btn{{border-radius:{sudut_bagikan}}}"
    )
}

fn html_tautan(user: &User, l: &Tautan, pratinjau: bool) -> String {
    if l.header() {
        return format!("<h2 class=\"hdr\">{}</h2>", esc(&l.title));
    }
    let gambar = l.thumb_image.as_deref().unwrap_or("");
    let emoji = l.thumb_emoji.as_deref().unwrap_or("");
    let thumb = if !gambar.is_empty() {
        format!("<img class=\"th\" src=\"{}\" alt=\"\">", esc(gambar))
    } else if !emoji.is_empty() {
        format!("<span class=\"th em\">{}</span>", esc(emoji))
    } else {
        String::new()
    };
    let anim = match l.animation.as_deref() {
        Some(a) if !a.is_empty() && a != "none" => format!(" an-{}", esc(a)),
        _ => String::new(),
    };
    let kelas_th = if thumb.is_empty() { "" } else { " has-th" };
    let href = format!("/go/{}/{}{}", user.id, l.id, if pratinjau { "?preview=1" } else { "" });
    let target = if pratinjau || l.new_tab != Some(false) { "target=\"_blank\" rel=\"noopener\"" } else { "" };
    let judul = if l.title.is_empty() { &l.url } else { &l.title };
    format!(
        "<a class=\"lk{anim}{kelas_th}\" href=\"{href}\" {target}>{thumb}<span class=\"lt\">{}</span><span class=\"dots\" data-url=\"{}\" data-title=\"{}\" title=\"Bagikan tautan ini\">⋯</span></a>",
        esc(judul),
        esc(&l.url),
        esc(&l.title)
    )
}

pub fn profil(user: &User, pratinjau: bool, origin: &str) -> String {
    let p = &user.profile;
    let t = &user.theme;
    let s = &user.settings;
    let nama = if p.display_name.is_empty() { format!("@{}", user.username) } else { p.display_name.clone() };
    let judul = if s.seo_title.is_empty() { nama.clone() } else { s.seo_title.clone() };
    let deskripsi = if !s.seo_desc.is_empty() {
        s.seo_desc.clone()
    } else if !p.bio.is_empty() {
        p.bio.clone()
    } else {
        format!("Tautan dari {nama}")
    };
    let url_halaman = format!("{origin}/{}", user.username);

    let sosial: String = user
        .socials
        .iter()
        .filter(|x| !x.value.is_empty())
        .filter_map(|x| {
            let info = meta::sosial(&x.jenis)?;
            let href = meta::href_sosial(&x.jenis, &x.value);
            if href.is_empty() {
                return None;
            }
            Some(format!(
                "<a class=\"soc\" href=\"{}\" target=\"_blank\" rel=\"noopener\" aria-label=\"{}\"><i class=\"{}\"></i></a>",
                esc(&href),
                esc(info.label),
                info.ikon
            ))
        })
        .collect();
    let blok_sosial = if sosial.is_empty() { String::new() } else { format!("<div class=\"socials\">{sosial}</div>") };
    let (sosial_atas, sosial_bawah) = if s.social_position == "bottom" {
        (String::new(), blok_sosial)
    } else {
        (blok_sosial, String::new())
    };

    let kini = util::sekarang();
    let tautan: String = user
        .links
        .iter()
        .filter(|l| tayang(l, kini))
        .map(|l| html_tautan(user, l, pratinjau))
        .collect();
    let tautan = if tautan.is_empty() { "<p class=\"empty\">Belum ada tautan.</p>".to_string() } else { tautan };

    let nama_inisial = if p.display_name.is_empty() { &user.username } else { &p.display_name };
    let avatar = if p.avatar.is_empty() {
        format!("<div class=\"avatar ini\">{}</div>", esc(&inisial(nama_inisial)))
    } else {
        format!("<img class=\"avatar\" src=\"{}\" alt=\"{}\">", esc(&p.avatar), esc(&nama))
    };
    let avatar_kecil = if p.avatar.is_empty() {
        format!("<div class=\"ini sm\">{}</div>", esc(&inisial(nama_inisial)))
    } else {
        format!("<img src=\"{}\" alt=\"\">", esc(&p.avatar))
    };
    let og_gambar = if p.avatar.is_empty() {
        String::new()
    } else {
        format!("<meta property=\"og:image\" content=\"{}\">", esc(&format!("{origin}{}", p.avatar)))
    };
    let robots = if s.hide_from_search { "<meta name=\"robots\" content=\"noindex\">" } else { "" };
    let bio = if p.bio.is_empty() { String::new() } else { format!("<p class=\"bio\">{}</p>", esc(&p.bio)) };
    let font = format!("{}:wght@400;500;600;700", urlencoding::encode(&t.font));
    let url_pendek = url_halaman.trim_start_matches("https://").trim_start_matches("http://");
    let data_halaman = serde_json::json!({ "url": url_halaman, "title": nama, "username": user.username })
        .to_string()
        .replace('<', "\\u003c");
    let un = esc(&user.username);

    format!(
        r#"<!doctype html>
<html lang="id"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{judul}</title>
<meta name="description" content="{deskripsi}">
<meta property="og:title" content="{judul}"><meta property="og:description" content="{deskripsi}">
<meta property="og:url" content="{og_url}">{og_gambar}
<meta name="twitter:card" content="summary">
{robots}
<link rel="preconnect" href="https://fonts.googleapis.com"><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family={font}&display=swap" rel="stylesheet">
<link rel="stylesheet" href="/vendor/fa/css/all.min.css">
<link rel="stylesheet" href="/static/profile.css">
<style>{css}</style>
</head><body>
<div class="bg"></div>
<button class="share-btn" id="shareBtn" aria-label="Bagikan"><i class="fa-solid fa-arrow-up-from-bracket"></i></button>
<main class="wrap">
  {avatar}
  <h1 class="name">{nama_esc}</h1>
  {bio}
  {sosial_atas}
  <div class="links">{tautan}</div>
  {sosial_bawah}
  <footer><a href="/" target="_blank" rel="noopener">⚡ Linkku</a></footer>
</main>

<div class="modal" id="shareModal" hidden>
  <div class="modal-card">
    <button class="x" data-close aria-label="Tutup">✕</button>
    <h3 id="shTitle">Bagikan halaman ini</h3>
    <div class="sh-head">
      {avatar_kecil}
      <div><b>{nama_esc}</b><small id="shUrl">{url_pendek}</small></div>
    </div>
    <img class="qr" id="shQr" src="/qr/{un}.png" alt="QR code">
    <div class="sh-grid">
      <button class="btn" id="shCopy"><i class="fa-regular fa-copy"></i> Salin tautan</button>
      <a class="btn" id="shWa" target="_blank" rel="noopener"><i class="fa-brands fa-whatsapp"></i> WhatsApp</a>
      <a class="btn" id="shTg" target="_blank" rel="noopener"><i class="fa-brands fa-telegram"></i> Telegram</a>
      <a class="btn" id="shMail"><i class="fa-solid fa-envelope"></i> Email</a>
      <a class="btn" id="shQrDl" download="qr-{un}.png" href="/qr/{un}.png?dl=1"><i class="fa-solid fa-qrcode"></i> Unduh QR</a>
      <button class="btn" id="shNative"><i class="fa-solid fa-share-nodes"></i> Lainnya</button>
    </div>
  </div>
</div>
<script>window.__PAGE__={data_halaman};</script>
<script src="/static/profile.js"></script>
</body></html>"#,
        judul = esc(&judul),
        deskripsi = esc(&deskripsi),
        og_url = esc(&url_halaman),
        css = css_tema(t),
        nama_esc = esc(&nama),
        url_pendek = esc(url_pendek),
    )
}

pub fn tidak_ditemukan(username: &str) -> String {
    format!(
        r#"<!doctype html><html lang="id"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Tidak ditemukan</title>
<style>body{{font-family:system-ui;display:grid;place-items:center;min-height:100vh;margin:0;background:#f3f3f1;color:#111;text-align:center}}a{{color:#7c3aed;font-weight:600}}</style></head>
<body><div><div style="font-size:64px">🔗</div><h1>Halaman @{} belum ada</h1><p>Mungkin nama penggunanya salah ketik.</p><p><a href="/">Buat halaman Linkku-mu sendiri →</a></p></div></body></html>"#,
        esc(username)
    )
}
