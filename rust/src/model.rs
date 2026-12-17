use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Serialize, Deserialize, Default)]
pub struct Db {
    pub meta: Meta,
    #[serde(default)]
    pub users: Vec<User>,
    #[serde(default)]
    pub events: Vec<Event>,
    #[serde(default)]
    pub sessions: Vec<Sesi>,
    #[serde(default)]
    pub logins: Vec<Masuk>,
    #[serde(flatten)]
    pub lain: Map<String, Value>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Meta {
    pub secret: String,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pengaturan: Option<AturDaftar>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kendali_fitur: Option<HashMap<String, AturFitur>>,
    #[serde(flatten)]
    pub lain: Map<String, Value>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct AturDaftar {
    pub pendaftaran: String,
    #[serde(default)]
    pub kode_undangan: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AturFitur {
    pub aktif: bool,
    #[serde(default)]
    pub pengecualian: Vec<Pengecualian>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Pengecualian {
    pub aktif: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub satker_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peran: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pengguna_id: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    pub username: String,
    #[serde(default)]
    pub email: String,
    pub password_hash: String,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub profile: Profil,
    #[serde(default)]
    pub theme: Tema,
    #[serde(default)]
    pub socials: Vec<Sosial>,
    #[serde(default)]
    pub settings: Setelan,
    #[serde(default)]
    pub links: Vec<Tautan>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sv: Option<i64>,
    #[serde(flatten)]
    pub lain: Map<String, Value>,
}

impl User {
    pub fn aktif(&self) -> bool {
        self.status.as_deref().unwrap_or("aktif") == "aktif"
    }

    pub fn versi_sesi(&self) -> i64 {
        self.sv.unwrap_or(0)
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Profil {
    pub display_name: String,
    pub bio: String,
    pub avatar: String,
    #[serde(flatten)]
    pub lain: Map<String, Value>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct Tema {
    pub preset: String,
    pub bg_type: String,
    pub bg_color: String,
    pub bg_color2: String,
    pub gradient_dir: String,
    pub bg_image: String,
    pub btn_fill: String,
    pub btn_shape: String,
    pub btn_color: String,
    pub btn_text_color: String,
    pub shadow_color: String,
    pub text_color: String,
    pub font: String,
    #[serde(flatten)]
    pub lain: Map<String, Value>,
}

impl Default for Tema {
    fn default() -> Self {
        Tema {
            preset: "default".into(),
            bg_type: "solid".into(),
            bg_color: "#f3f3f1".into(),
            bg_color2: "#c7d2fe".into(),
            gradient_dir: "to bottom".into(),
            bg_image: String::new(),
            btn_fill: "fill".into(),
            btn_shape: "pill".into(),
            btn_color: "#ffffff".into(),
            btn_text_color: "#111111".into(),
            shadow_color: "#000000".into(),
            text_color: "#111111".into(),
            font: "Inter".into(),
            lain: Map::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Sosial {
    #[serde(rename = "type")]
    pub jenis: String,
    #[serde(default)]
    pub value: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct Setelan {
    pub social_position: String,
    pub seo_title: String,
    pub seo_desc: String,
    pub hide_from_search: bool,
    #[serde(flatten)]
    pub lain: Map<String, Value>,
}

impl Default for Setelan {
    fn default() -> Self {
        Setelan {
            social_position: "top".into(),
            seo_title: String::new(),
            seo_desc: String::new(),
            hide_from_search: true,
            lain: Map::new(),
        }
    }
}

fn jenis_link() -> String {
    "link".into()
}

fn benar() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Tautan {
    pub id: String,
    #[serde(rename = "type", default = "jenis_link")]
    pub jenis: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: String,
    #[serde(default = "benar")]
    pub visible: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumb_emoji: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumb_image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clicks: Option<i64>,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_tab: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule_start: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule_end: Option<String>,
    #[serde(flatten)]
    pub lain: Map<String, Value>,
}

impl Tautan {
    pub fn header(&self) -> bool {
        self.jenis == "header"
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Event {
    pub u: String,
    pub k: String,
    pub t: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub l: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Sesi {
    pub id: String,
    pub u: String,
    pub dibuat: i64,
    pub aktif: i64,
    pub kedaluwarsa: i64,
    #[serde(default)]
    pub ip: Option<String>,
    #[serde(default)]
    pub ua: Option<String>,
    #[serde(default)]
    pub lewat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dicabut: Option<i64>,
    #[serde(flatten)]
    pub lain: Map<String, Value>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Masuk {
    pub id: i64,
    pub t: i64,
    pub username: String,
    #[serde(default)]
    pub ip: Option<String>,
    #[serde(default)]
    pub ua: Option<String>,
    pub hasil: String,
}
