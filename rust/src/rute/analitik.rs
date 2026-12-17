use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use axum::Json;
use axum::extract::{Query, State};
use indexmap::IndexMap;
use serde_json::{Value, json};

use crate::App;
use crate::auth::Sesiku;
use crate::error::{Hasil, belum_masuk};
use crate::util;

const SEHARI: i64 = 86_400_000;

fn tanggal(ms: i64) -> String {
    util::iso(ms)[..10].to_string()
}

pub async fn analitik(State(app): State<Arc<App>>, s: Sesiku, Query(q): Query<HashMap<String, String>>) -> Hasil<Json<Value>> {
    let hari = q.get("days").and_then(|d| d.parse::<i64>().ok()).filter(|d| *d != 0).unwrap_or(7).clamp(1, 365);
    let kini = util::sekarang();
    let sejak = kini - hari * SEHARI;

    app.db.baca(|db| {
        let user = db.user(&s.id).ok_or_else(belum_masuk)?;

        let mut harian: IndexMap<String, (u64, u64)> = (0..hari)
            .rev()
            .map(|i| (tanggal(kini - i * SEHARI), (0, 0)))
            .collect();
        let mut unik = HashSet::new();
        let mut per_tautan: HashMap<&str, u64> = HashMap::new();
        let mut perangkat: IndexMap<&str, u64> = IndexMap::new();
        let mut sumber: IndexMap<&str, u64> = IndexMap::new();
        let (mut kunjungan, mut klik) = (0u64, 0u64);

        for e in db.events.iter().filter(|e| e.u == s.id && e.t >= sejak) {
            let slot = harian.get_mut(&tanggal(e.t));
            match e.k.as_str() {
                "v" => {
                    kunjungan += 1;
                    unik.insert(e.h.as_deref().unwrap_or(""));
                    if let Some(slot) = slot {
                        slot.0 += 1;
                    }
                    *perangkat.entry(e.dv.as_deref().unwrap_or("undefined")).or_default() += 1;
                    *sumber.entry(e.r.as_deref().unwrap_or("undefined")).or_default() += 1;
                }
                "c" => {
                    klik += 1;
                    if let Some(slot) = slot {
                        slot.1 += 1;
                    }
                    *per_tautan.entry(e.l.as_deref().unwrap_or("")).or_default() += 1;
                }
                _ => {}
            }
        }

        let mut tautan: Vec<Value> = user
            .links
            .iter()
            .filter(|l| !l.header())
            .map(|l| {
                let judul = if l.title.is_empty() { &l.url } else { &l.title };
                json!({
                    "id": l.id,
                    "title": judul,
                    "url": l.url,
                    "clicks": per_tautan.get(l.id.as_str()).copied().unwrap_or(0),
                    "total": l.clicks.unwrap_or(0),
                })
            })
            .collect();
        tautan.sort_by_key(|t| std::cmp::Reverse(t["clicks"].as_u64().unwrap_or(0)));

        let mut rujukan: Vec<(&str, u64)> = sumber.into_iter().collect();
        rujukan.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        rujukan.truncate(8);

        let ctr = if kunjungan > 0 { (klik as f64 / kunjungan as f64 * 1000.0).round() / 10.0 } else { 0.0 };

        Ok(Json(json!({
            "days": hari,
            "totals": { "views": kunjungan, "clicks": klik, "unique": unik.len(), "ctr": ctr },
            "daily": harian.iter().map(|(d, (v, c))| json!({ "date": d, "views": v, "clicks": c })).collect::<Vec<_>>(),
            "links": tautan,
            "devices": perangkat,
            "referrers": rujukan,
        })))
    })
}
