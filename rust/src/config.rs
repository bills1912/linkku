use std::env;
use std::path::PathBuf;

pub struct Config {
    pub port: u16,
    pub data_dir: PathBuf,
    pub aset_dir: PathBuf,
    pub public_url: String,
    pub kode_daftar: String,
    pub jwt_env: Option<String>,
    pub cookie_secure: bool,
    pub versi: String,
    pub komit: Option<String>,
}

fn var(nama: &str) -> Option<String> {
    env::var(nama).ok().filter(|v| !v.is_empty())
}

impl Config {
    pub fn dari_env() -> Config {
        let aset_dir = PathBuf::from(var("ASSETS_DIR").unwrap_or_else(|| "..".into()));
        let versi = std::fs::read_to_string(aset_dir.join("package.json"))
            .ok()
            .and_then(|isi| serde_json::from_str::<serde_json::Value>(&isi).ok())
            .and_then(|v| v["version"].as_str().map(String::from))
            .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());

        Config {
            port: var("PORT").and_then(|p| p.parse().ok()).unwrap_or(3000),
            data_dir: var("DATA_DIR")
                .or_else(|| var("RAILWAY_VOLUME_MOUNT_PATH"))
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("data")),
            aset_dir,
            public_url: var("PUBLIC_URL").unwrap_or_default().trim_end_matches('/').to_string(),
            kode_daftar: var("REGISTRATION_CODE").unwrap_or_default(),
            jwt_env: var("JWT_SECRET"),
            cookie_secure: var("COOKIE_SECURE").is_some(),
            versi: format!("{versi}-rust"),
            komit: var("RAILWAY_GIT_COMMIT_SHA").map(|s| s.chars().take(7).collect()),
        }
    }

    pub fn publik(&self) -> PathBuf {
        self.aset_dir.join("public")
    }

    pub fn vendor(&self) -> PathBuf {
        self.aset_dir.join("node_modules")
    }
}
