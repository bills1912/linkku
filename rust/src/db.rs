use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::Notify;

use crate::model::{Db, Event, Meta, User};
use crate::util;

const MAKS_EVENT: usize = 300_000;

pub struct Store {
    data: Mutex<Db>,
    simpan: Notify,
    berkas: PathBuf,
    pub data_dir: PathBuf,
    pub upload_dir: PathBuf,
}

impl Store {
    pub fn buka(data_dir: &Path) -> io::Result<Arc<Store>> {
        let upload_dir = data_dir.join("uploads");
        std::fs::create_dir_all(&upload_dir)?;
        let berkas = data_dir.join("db.json");

        let (db, baru) = match std::fs::read(&berkas) {
            Ok(isi) => {
                let db: Db = serde_json::from_slice(&isi)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("db.json rusak: {e}")))?;
                (db, false)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let db = Db {
                    meta: Meta {
                        secret: util::acak_hex(32),
                        created_at: util::sekarang(),
                        ..Default::default()
                    },
                    ..Default::default()
                };
                (db, true)
            }
            Err(e) => return Err(e),
        };

        let store = Arc::new(Store {
            data: Mutex::new(db),
            simpan: Notify::new(),
            berkas,
            data_dir: data_dir.to_path_buf(),
            upload_dir,
        });
        if baru {
            store.tulis_sekarang()?;
        }
        Ok(store)
    }

    pub fn baca<R>(&self, f: impl FnOnce(&Db) -> R) -> R {
        let db = self.data.lock().unwrap();
        f(&db)
    }

    pub fn ubah<R>(&self, f: impl FnOnce(&mut Db) -> R) -> R {
        let hasil = {
            let mut db = self.data.lock().unwrap();
            f(&mut db)
        };
        self.simpan.notify_one();
        hasil
    }

    pub fn tulis_sekarang(&self) -> io::Result<()> {
        let isi = self.baca(|db| serde_json::to_vec(db))?;
        let tmp = self.berkas.with_extension("json.tmp");
        std::fs::write(&tmp, isi)?;
        std::fs::rename(&tmp, &self.berkas)
    }

    pub fn jalankan_penyimpan(self: &Arc<Self>) {
        let store = Arc::clone(self);
        tokio::spawn(async move {
            loop {
                store.simpan.notified().await;
                tokio::time::sleep(Duration::from_millis(300)).await;
                let s = Arc::clone(&store);
                match tokio::task::spawn_blocking(move || s.tulis_sekarang()).await {
                    Ok(Err(e)) => eprintln!("Gagal menyimpan db.json: {e}"),
                    Err(e) => eprintln!("Gagal menyimpan db.json: {e}"),
                    Ok(Ok(())) => {}
                }
            }
        });
    }
}

impl Db {
    pub fn user(&self, id: &str) -> Option<&User> {
        self.users.iter().find(|u| u.id == id)
    }

    pub fn user_mut(&mut self, id: &str) -> Option<&mut User> {
        self.users.iter_mut().find(|u| u.id == id)
    }

    pub fn tambah_event(&mut self, ev: Event) {
        self.events.push(ev);
        if self.events.len() > MAKS_EVENT {
            let lebih = self.events.len() - MAKS_EVENT;
            self.events.drain(..lebih);
        }
    }
}
