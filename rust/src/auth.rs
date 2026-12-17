use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::request::Parts;
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use crate::App;
use crate::error::{Galat, Hasil, belum_masuk};
use crate::kendali;
use crate::model::{AturDaftar, Db, Masuk, Sesi};
use crate::util;

pub const MASA_SESI: i64 = 30 * 86_400_000;

#[derive(Serialize, Deserialize)]
struct Klaim {
    sub: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sid: Option<String>,
    #[serde(default)]
    sv: i64,
    iat: i64,
    exp: i64,
}

pub struct Klien {
    pub ip: String,
    pub ua: String,
    pub https: bool,
    pub origin: String,
    pub jar: CookieJar,
}

impl FromRequestParts<Arc<App>> for Klien {
    type Rejection = Galat;

    async fn from_request_parts(parts: &mut Parts, app: &Arc<App>) -> Result<Self, Self::Rejection> {
        let alamat = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0)
            .unwrap_or_else(|| SocketAddr::from(([0, 0, 0, 0], 0)));
        let h = &parts.headers;
        Ok(Klien {
            ip: util::ip_klien(h, alamat),
            ua: util::user_agent(h).chars().take(300).collect(),
            https: util::protokol(h) == "https",
            origin: util::origin(h, &app.cfg.public_url),
            jar: CookieJar::from_headers(h),
        })
    }
}

pub struct Sesiku {
    pub id: String,
    pub lewat: Option<String>,
}

fn baca_token(app: &App, token: &str) -> Option<Klaim> {
    let kunci = DecodingKey::from_secret(app.jwt.as_bytes()).ok()?;
    jsonwebtoken::decode::<Klaim>(token, &kunci, &Validation::new(Algorithm::HS256))
        .ok()
        .map(|d| d.claims)
}

pub fn sid_dari(app: &App, jar: &CookieJar) -> Option<String> {
    jar.get("token").and_then(|c| baca_token(app, c.value())).and_then(|k| k.sid)
}

impl FromRequestParts<Arc<App>> for Sesiku {
    type Rejection = Galat;

    async fn from_request_parts(parts: &mut Parts, app: &Arc<App>) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar.get("token").map(|c| c.value().to_string()).unwrap_or_default();
        let klaim = baca_token(app, &token).ok_or_else(belum_masuk)?;
        let kini = util::sekarang();

        let (lewat, perlu_sentuh) = app.db.baca(|db| {
            let user = db.user(&klaim.sub).ok_or_else(belum_masuk)?;
            if !user.aktif() || klaim.sv != user.versi_sesi() {
                return Err(belum_masuk());
            }
            let Some(sid) = &klaim.sid else {
                return Ok((None, false));
            };
            let s = db.sessions.iter().find(|s| &s.id == sid).ok_or_else(belum_masuk)?;
            if s.dicabut.is_some() || s.kedaluwarsa < kini {
                return Err(belum_masuk());
            }
            Ok((s.lewat.clone(), kini - s.aktif > 60_000))
        })?;

        if perlu_sentuh {
            app.db.ubah(|db| {
                if let Some(s) = db.sessions.iter_mut().find(|s| Some(&s.id) == klaim.sid.as_ref()) {
                    s.aktif = kini;
                }
            });
        }

        let tolak = app.db.baca(|db| kendali::periksa(db, parts.method.as_str(), parts.uri.path(), &klaim.sub));
        if let Some(isi) = tolak {
            return Err(Galat::dengan_isi(403, isi));
        }
        Ok(Sesiku { id: klaim.sub, lewat })
    }
}

pub fn buat_sesi(app: &App, db: &mut Db, klien: &Klien, user_id: &str, lewat: Option<String>) -> Hasil<Cookie<'static>> {
    let kini = util::sekarang();
    let sid = util::acak_hex(16);
    let sv = db.user(user_id).map(|u| u.versi_sesi()).unwrap_or(0);
    db.sessions.push(Sesi {
        id: sid.clone(),
        u: user_id.to_string(),
        dibuat: kini,
        aktif: kini,
        kedaluwarsa: kini + MASA_SESI,
        ip: Some(klien.ip.clone()),
        ua: Some(klien.ua.clone()).filter(|u| !u.is_empty()),
        lewat,
        dicabut: None,
        lain: Default::default(),
    });
    db.sessions
        .retain(|s| s.kedaluwarsa > kini && s.dicabut.is_none_or(|t| t > kini - 86_400_000));
    if db.sessions.len() > 5000 {
        let lebih = db.sessions.len() - 5000;
        db.sessions.drain(..lebih);
    }

    let klaim = Klaim {
        sub: user_id.to_string(),
        sid: Some(sid),
        sv,
        iat: kini / 1000,
        exp: (kini + MASA_SESI) / 1000,
    };
    let kunci = EncodingKey::from_secret(app.jwt.as_bytes()).map_err(Galat::server)?;
    let token = jsonwebtoken::encode(&Header::default(), &klaim, &kunci).map_err(Galat::server)?;

    Ok(Cookie::build(("token", token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(app.cfg.cookie_secure || klien.https)
        .max_age(time::Duration::milliseconds(MASA_SESI))
        .build())
}

pub fn hapus_cookie() -> Cookie<'static> {
    Cookie::build(("token", "")).path("/").build()
}

pub fn catat_masuk(db: &mut Db, klien: &Klien, username: &str, hasil: &str) {
    let id = db.logins.last().map(|m| m.id).unwrap_or(0) + 1;
    db.logins.push(Masuk {
        id,
        t: util::sekarang(),
        username: username.chars().take(120).collect(),
        ip: Some(klien.ip.clone()),
        ua: Some(klien.ua.clone()).filter(|u| !u.is_empty()),
        hasil: hasil.to_string(),
    });
    if db.logins.len() > 3000 {
        let lebih = db.logins.len() - 3000;
        db.logins.drain(..lebih);
    }
}

pub fn pengaturan_daftar(app: &App, db: &Db) -> AturDaftar {
    if let Some(p) = &db.meta.pengaturan {
        return p.clone();
    }
    if app.cfg.kode_daftar.is_empty() {
        AturDaftar { pendaftaran: "terbuka".into(), kode_undangan: String::new() }
    } else {
        AturDaftar { pendaftaran: "kode".into(), kode_undangan: app.cfg.kode_daftar.clone() }
    }
}

pub fn batasi(app: &App, ip: &str, path: &str, maks: usize, jendela_ms: i64) -> Hasil<()> {
    let kini = util::sekarang();
    let mut hits = app.hits.lock().unwrap();
    let daftar = hits.entry(format!("{ip}{path}")).or_default();
    daftar.retain(|t| kini - t < jendela_ms);
    if daftar.len() >= maks {
        return Err(Galat::new(429, "Terlalu banyak percobaan. Coba lagi beberapa menit lagi."));
    }
    daftar.push(kini);
    Ok(())
}

pub async fn hash_sandi(sandi: String) -> Hasil<String> {
    tokio::task::spawn_blocking(move || {
        bcrypt::hash_with_result(sandi, 10).map(|h| h.format_for_version(bcrypt::Version::TwoA))
    })
    .await
    .map_err(Galat::server)?
    .map_err(Galat::server)
}

pub async fn sandi_cocok(sandi: String, hash: String) -> bool {
    tokio::task::spawn_blocking(move || bcrypt::verify(sandi, &hash).unwrap_or(false))
        .await
        .unwrap_or(false)
}
