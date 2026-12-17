# Linkku — backend Rust

Penulisan ulang backend Linkku (`server.js`) dengan Rust + Axum. API, cookie, dan format `db.json` sama persis dengan versi Node, jadi `public/` dipakai tanpa diubah dan kedua versi bisa membaca data yang sama.

Belum diport: API Master Admin (`lib/master.js`). Rute `/api/master/*` dan `/api/sso/*` menjawab 503.

## Menjalankan

```bash
cd rust
npm ci --prefix ..        # sekali saja, untuk file vendor (Font Awesome, Chart.js, Sortable)
cargo run                 # http://localhost:3000, data di rust/data/
cargo test
```

Variabel lingkungan sama dengan versi Node (`PORT`, `REGISTRATION_CODE`, `JWT_SECRET`, `PUBLIC_URL`, `COOKIE_SECURE`, `DATA_DIR`), ditambah `ASSETS_DIR` (folder berisi `public/` dan `node_modules/`, bawaan `..`).

## Deploy ke Railway

Service `linkku-rust`, terpisah dari service Node, dari repo yang sama:

- Dockerfile path `rust/Dockerfile`, start command `linkku`, healthcheck `/healthz`.
- Watch paths `rust/**`, `public/**`, `package.json`, `package-lock.json`.
- Volume sendiri di `/data`.

`railway.json` di root hanya berlaku untuk service Node. Railway tidak lagi menerapkan Config as Code ke service baru.

## Peta konsep Rust

| Konsep | Di mana | Apa yang terjadi |
|---|---|---|
| `struct` + `serde` | `src/model.rs` | `db.json` dibaca ke tipe yang jelas. `#[serde(default)]` mengisi field yang hilang, `#[serde(flatten)] lain` menyimpan field yang tidak dikenal supaya tidak terhapus |
| `Option<T>` | `model.rs`, `auth.rs` | Nilai yang mungkin kosong (`status`, `sid`, `thumbImage`). Tidak ada `undefined`/`null` diam-diam |
| `Result<T, E>` dan `?` | `error.rs`, semua `rute/` | Setiap handler mengembalikan `Hasil<T>`. `?` menghentikan fungsi dan mengubah galat jadi respons JSON lewat `impl IntoResponse for Galat` |
| Ownership & borrowing | `rute/tautan.rs` (`urutkan`, `duplikat`) | `std::mem::take`, `.clone()`, `iter_mut()` — kapan data dipindah, dipinjam, atau disalin |
| `Arc<Mutex<…>>` | `db.rs` | Satu salinan data dipakai bersama banyak request. `baca`/`ubah` menerima closure, jadi kunci tidak mungkin tertahan melewati `.await` |
| Closure generik | `db.rs`, `rute/saya.rs` (`dengan_user`) | `impl FnOnce(&mut User) -> Hasil<R>` |
| async & `tokio` | `main.rs`, `db.rs` | `tokio::spawn` untuk penyimpan latar, `Notify` untuk debounce 300 ms, `spawn_blocking` untuk bcrypt dan tulis file |
| Trait & extractor | `auth.rs` | `impl FromRequestParts for Sesiku` — pengganti middleware `auth` Express. Handler yang meminta `Sesiku` otomatis wajib login |
| `LazyLock` | `meta.rs`, `kendali.rs` | Data statis (preset tema, regex) dibuat sekali saat pertama dipakai |
| Pattern matching | `render.rs`, `meta.rs` | `match`, `let … else`, `if let` |
| Unit test | `#[cfg(test)]` di `util.rs`, `meta.rs`, `kendali.rs` | `cargo test` |
