/**
 * API MASTER ADMIN — dipanggil HANYA oleh server aplikasi "Master Admin" (repo bills1912/master-admin-apps), protokol 1.
 * Linkku tidak memakai satker (multiSatker: false).
 *
 * Keamanan: setiap permintaan ditandatangani HMAC-SHA256 dengan rahasia bersama MASTER_API_SECRET
 * (variabel Railway, minimal 32 karakter, sama persis dengan yang disimpan di Master Admin).
 *   X-Master-Waktu : waktu kirim (milidetik)  → ditolak bila selisih > 5 menit
 *   X-Master-Nonce : acak sekali pakai        → ditolak bila dipakai ulang (anti replay)
 *   X-Master-Tanda : hex(HMAC(rahasia, METHOD \n PATH?QUERY \n WAKTU \n NONCE \n sha256(BODY)))
 * Tanpa MASTER_API_SECRET, seluruh API ini mati (503).
 *
 * Login sekali klik: POST /api/master/sso {penggunaId?} → token 60 detik → GET /api/sso/<token>
 * → sesi SATU akun nyata (bawaan: akun aktif pertama), ditandai "lewat Master Admin":
 *   ganti kata sandi & hapus akun ditolak dari sesi itu.
 */
const express = require('express');
const crypto = require('crypto');
const bcrypt = require('bcryptjs');

const RAHASIA = (process.env.MASTER_API_SECRET || '').trim();
const sha = (b) => crypto.createHash('sha256').update(b).digest('hex');
const teks = (v, n) => (typeof v === 'string' ? v.trim().slice(0, n) : '');
const nonceTerpakai = new Map();
/** Catatan masuk yang merupakan kegagalan (catatan "tindakan Master Admin" bukan kegagalan) */
const gagal = (hasil) => /^(gagal|ditolak)/.test(hasil);
setInterval(() => { const t = Date.now() - 11 * 60e3; for (const [k, v] of nonceTerpakai) if (v < t) nonceTerpakai.delete(k); }, 60e3).unref();

/**
 * @param {object} p
 * @param {object} p.db           modul lib/db
 * @param {Function} p.origin     (req) => alamat publik aplikasi
 * @param {Function} p.buatSesi   (req, res, user, lewat) => membuat sesi + cookie
 * @param {Function} p.cabutSesiPengguna (user) => mengakhiri semua sesi pengguna
 * @param {Function} p.hapusAkunPengguna (user) => menghapus akun beserta tautan, unggahan, statistik, sesi
 * @param {Function} p.catatMasuk (req, username, hasil) => catatan masuk
 * @param {Function} p.pengaturan () => pengaturan pendaftaran saat ini
 */
const { kendali } = require('./fitur');

module.exports = function apiMaster({ db, versi = null, komit = null, origin, buatSesi, cabutSesiPengguna, hapusAkunPengguna, catatMasuk, pengaturan, validUsername, newUser }) {
  const r = express.Router();
  const S = () => db.state;
  const aktif = (u) => (u.status || 'aktif') === 'aktif';

  /* ---------- Login sekali klik (GET biasa dari browser pengelola, tanpa tanda tangan) ---------- */
  const tokenSso = new Map();
  setInterval(() => { const t = Date.now(); for (const [k, v] of tokenSso) if (v.kedaluwarsa < t) tokenSso.delete(k); }, 30e3).unref();
  r.get('/sso/:token', (req, res) => {
    const kunci = sha(String(req.params.token || ''));
    const t = tokenSso.get(kunci);
    tokenSso.delete(kunci);
    if (!t || t.kedaluwarsa < Date.now()) return res.status(410).type('text/plain').send('Tautan masuk sudah kedaluwarsa. Buka lagi dari Master Admin.');
    const u = S().users.find((x) => x.id === t.penggunaId && aktif(x));
    if (!u) return res.status(404).type('text/plain').send('Akun tidak lagi aktif.');
    buatSesi(req, res, u, t.nama);
    catatMasuk(req, u.username, `berhasil (via Master Admin: ${t.nama})`);
    res.set('Cache-Control', 'no-store');
    res.redirect(303, '/admin');
  });

  /* ---------- Pemeriksaan tanda tangan (semua /master/*) ---------- */
  r.use('/master', express.raw({ type: () => true, limit: '100kb' }), (req, res, next) => {
    if (RAHASIA.length < 32) return res.status(503).json({ pesan: 'API Master belum diaktifkan (MASTER_API_SECRET belum diatur).' });
    const waktu = Number(req.get('x-master-waktu'));
    const nonce = req.get('x-master-nonce') || '';
    const tanda = req.get('x-master-tanda') || '';
    if (!Number.isFinite(waktu) || Math.abs(Date.now() - waktu) > 5 * 60e3) return res.status(401).json({ pesan: 'Waktu permintaan tidak valid.' });
    if (!/^[A-Za-z0-9_-]{16,64}$/.test(nonce) || nonceTerpakai.has(nonce)) return res.status(401).json({ pesan: 'Permintaan ditolak (nonce).' });
    const mentah = Buffer.isBuffer(req.body) ? req.body : Buffer.alloc(0);
    const harap = crypto.createHmac('sha256', RAHASIA).update(`${req.method}\n${req.originalUrl}\n${waktu}\n${nonce}\n${sha(mentah)}`).digest('hex');
    const a = Buffer.from(harap), b = Buffer.from(tanda);
    if (a.length !== b.length || !crypto.timingSafeEqual(a, b)) return res.status(401).json({ pesan: 'Tanda tangan Master Admin tidak valid.' });
    nonceTerpakai.set(nonce, Date.now());
    try { req.isi = mentah.length ? JSON.parse(mentah.toString('utf8')) : {}; } catch { return res.status(400).json({ pesan: 'Format data tidak valid.' }); }
    next();
  });

  /** Kunjungan & klik dalam rentang hari tertentu, per pengguna */
  function hitungAktivitas(hari) {
    const sejak = Date.now() - hari * 864e5;
    const per = new Map();
    let v = 0, c = 0;
    for (const e of S().events) {
      if (e.t < sejak) continue;
      const x = per.get(e.u) || { v: 0, c: 0 };
      if (e.k === 'v') { x.v++; v++; } else if (e.k === 'c') { x.c++; c++; }
      per.set(e.u, x);
    }
    return { per, v, c };
  }
  const sesiBerlaku = () => (S().sessions || []).filter((s) => !s.dicabut && s.kedaluwarsa > Date.now());

  r.get('/master/info', (req, res) => {
    const terakhir = (S().logins || []).filter((l) => l.hasil.startsWith('berhasil')).at(-1);
    res.json({
      aplikasi: 'linkku', nama: 'Linkku', protokol: 1, versi, komit,
      keterangan: 'Halaman link-in-bio internal: tautan, tema, QR, dan analitik kunjungan/klik',
      logo: '/static/logo.svg',
      peran: [{ kode: 'pengguna', nama: 'Pengguna', keterangan: 'Mengelola halaman tautannya sendiri' }],
      jumlahSatker: 0, jumlahPengguna: S().users.filter(aktif).length, aktivitasTerakhir: terakhir ? new Date(terakhir.t).toISOString() : null,
      caraBuatPengguna: 'sandi', multiSatker: false,
      fitur: ['statistik', 'log-masuk', 'sesi', 'pengaturan', 'sso-pengguna', 'hapus-pengguna', 'kendali-fitur'],
    });
  });

  r.get('/master/statistik', (req, res) => {
    const a7 = hitungAktivitas(7), a30 = hitungAktivitas(30);
    const users = S().users;
    const tautan = users.reduce((t, u) => t + u.links.filter((l) => l.type !== 'header').length, 0);
    const tanpaTautan = users.filter((u) => aktif(u) && !u.links.some((l) => l.type !== 'header' && l.visible)).length;
    const gagal24 = (S().logins || []).filter((l) => gagal(l.hasil) && l.t > Date.now() - 864e5).length;
    res.json({ kartu: [
      { label: 'Pengguna aktif', nilai: users.filter(aktif).length },
      { label: 'Kunjungan 7 hari', nilai: a7.v }, { label: 'Klik 7 hari', nilai: a7.c },
      { label: 'CTR 7 hari', nilai: a7.v ? `${((a7.c / a7.v) * 100).toFixed(1)}%` : '0%' },
      { label: 'Kunjungan 30 hari', nilai: a30.v },
      { label: 'Halaman dikunjungi (30 hari)', nilai: [...a30.per.values()].filter((x) => x.v > 0).length },
      { label: 'Total tautan', nilai: tautan },
      { label: 'Halaman tanpa tautan tampil', nilai: tanpaTautan, peringatan: tanpaTautan > 0 },
      { label: 'Gagal masuk 24 jam', nilai: gagal24, peringatan: gagal24 >= 10 },
      { label: 'Sedang masuk', nilai: sesiBerlaku().length },
    ] });
  });

  r.get('/master/pengguna', (req, res) => {
    const a30 = hitungAktivitas(30);
    const masuk = new Map();
    for (const l of S().logins || []) if (l.hasil.startsWith('berhasil')) masuk.set(l.username, l.t);
    res.json(S().users.map((u) => {
      const x = a30.per.get(u.id) || { v: 0, c: 0 };
      const n = u.links.filter((l) => l.type !== 'header').length;
      return {
        id: u.id, username: u.username, nama: u.profile.displayName || u.username, peran: 'pengguna', aktif: aktif(u),
        dibuatPada: new Date(u.createdAt).toISOString(), loginTerakhir: masuk.has(u.username) ? new Date(masuk.get(u.username)).toISOString() : null,
        keterangan: `${origin(req).replace(/^https?:\/\//, '')}/${u.username} · ${n} tautan · ${x.v} kunjungan & ${x.c} klik (30 hari)`,
      };
    }));
  });

  /** Akun baru dengan password sementara (email bisa diganti pengguna di Pengaturan). */
  r.post('/master/pengguna', async (req, res) => {
    const b = req.isi;
    const username = teks(b.username, 30).toLowerCase();
    const nama = teks(b.nama, 60);
    if (!validUsername(username)) return res.status(400).json({ pesan: 'Username 3–30 karakter: huruf kecil, angka, titik, minus, garis bawah.' });
    if (S().users.some((u) => u.username === username)) return res.status(409).json({ pesan: 'Username sudah dipakai.' });
    const huruf = 'abcdefghjkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789';
    const sandi = Array.from({ length: 12 }, () => huruf[crypto.randomInt(huruf.length)]).join('');
    const user = newUser({ username, email: `${username}@linkku.local`, passwordHash: await bcrypt.hash(sandi, 10), displayName: nama });
    S().users.push(user);
    db.save();
    catatMasuk(req, username, 'tindakan Master Admin: akun dibuat');
    res.json({ id: user.id, passwordSementara: sandi });
  });

  r.patch('/master/pengguna/:id', async (req, res) => {
    const u = S().users.find((x) => x.id === req.params.id);
    if (!u) return res.status(404).json({ pesan: 'Pengguna tidak ditemukan.' });
    const b = req.isi;
    const catatan = [];
    let sandi = null;
    if (typeof b.nama === 'string' && b.nama.trim().length >= 2) { u.profile.displayName = teks(b.nama, 60); catatan.push('nama diubah'); }
    if (typeof b.aktif === 'boolean' && b.aktif !== aktif(u)) {
      u.status = b.aktif ? 'aktif' : 'nonaktif'; catatan.push(b.aktif ? 'diaktifkan' : 'dinonaktifkan (halaman disembunyikan)');
      if (!b.aktif) cabutSesiPengguna(u);
    }
    if (b.resetPassword === true) {
      const huruf = 'abcdefghjkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789';
      sandi = Array.from({ length: 12 }, () => huruf[crypto.randomInt(huruf.length)]).join('');
      u.passwordHash = await bcrypt.hash(sandi, 10);
      cabutSesiPengguna(u);
      catatan.push('kata sandi direset');
    }
    db.save();
    if (catatan.length) catatMasuk(req, u.username, `tindakan Master Admin: ${catatan.join(', ')}`);
    res.json({ ok: true, passwordSementara: sandi });
  });

  /** Hapus akun permanen (halaman, tautan, unggahan, statistik, sesi). Master Admin wajib mengirim username sebagai konfirmasi. */
  r.post('/master/pengguna/:id/hapus', (req, res) => {
    const u = S().users.find((x) => x.id === req.params.id);
    if (!u) return res.status(404).json({ pesan: 'Pengguna tidak ditemukan.' });
    if (teks(req.isi && req.isi.konfirmasi, 60).toLowerCase() !== u.username.toLowerCase()) return res.status(400).json({ pesan: 'Konfirmasi username tidak cocok.' });
    hapusAkunPengguna(u);
    catatMasuk(req, u.username, 'tindakan Master Admin: akun dihapus permanen');
    res.json({ ok: true });
  });

  /* ---------- Kendali fitur (aktif/nonaktif untuk semua atau per pengguna) ---------- */
  r.get('/master/kendali-fitur', (req, res) => {
    const nama = new Map(S().users.map((u) => [u.id, `${u.profile?.displayName || u.username} (@${u.username})`]));
    const d = kendali.untukMaster([{ kode: 'pengguna', nama: 'Pengguna' }]);
    d.fitur.forEach((f) => { f.pengecualian = f.pengecualian.map((p) => ({ ...p, label: nama.get(p.penggunaId) || p.label || null })); });
    res.json({ ...d, catatan: 'Mengedit tautan, profil dasar, dan halaman publik selalu aktif.' });
  });
  r.patch('/master/kendali-fitur', (req, res) => {
    try { kendali.simpan(req.isi || {}, ['pengguna']); } catch (e) { return res.status(400).json({ pesan: e.message }); }
    catatMasuk(req, 'master-admin', `tindakan Master Admin: kendali fitur ${String((req.isi || {}).kode)} → ${(req.isi || {}).aktif ? 'aktif' : 'nonaktif'}`);
    res.json({ ok: true });
  });

  /* ---------- Pengaturan pendaftaran ---------- */
  r.get('/master/pengaturan', (req, res) => {
    const p = pengaturan();
    res.json({ bagian: [{
      judul: 'Pendaftaran akun', keterangan: 'Siapa yang boleh membuat halaman Linkku.',
      isian: [
        { kunci: 'pendaftaran', label: 'Mode pendaftaran', jenis: 'pilihan', nilai: p.pendaftaran, opsi: [
          { nilai: 'kode', label: 'Dengan kode undangan', keterangan: 'Disarankan: hanya yang tahu kode undangan yang bisa mendaftar' },
          { nilai: 'tertutup', label: 'Ditutup', keterangan: 'Tidak ada pendaftaran baru; akun dibuat dari Master Admin' },
          { nilai: 'terbuka', label: 'Terbuka', keterangan: 'Siapa pun yang tahu alamatnya bisa mendaftar' },
        ] },
        { kunci: 'kode_undangan', label: 'Kode undangan', jenis: 'teks', nilai: p.kodeUndangan, bantuan: 'Dipakai saat mode "Dengan kode undangan". Minimal 6 karakter.' },
      ],
    }] });
  });
  r.patch('/master/pengaturan', (req, res) => {
    const n = (req.isi && req.isi.nilai) || {};
    const p = pengaturan();
    const baru = { ...p };
    if (n.pendaftaran !== undefined) {
      if (!['kode', 'tertutup', 'terbuka'].includes(n.pendaftaran)) return res.status(400).json({ pesan: 'Mode pendaftaran tidak valid.' });
      baru.pendaftaran = n.pendaftaran;
    }
    if (n.kode_undangan !== undefined) {
      const k = teks(n.kode_undangan, 60);
      if (k.length < 6) return res.status(400).json({ pesan: 'Kode undangan minimal 6 karakter.' });
      baru.kodeUndangan = k;
    }
    if (baru.pendaftaran === 'kode' && (baru.kodeUndangan || '').length < 6) return res.status(400).json({ pesan: 'Isi kode undangan (minimal 6 karakter) untuk mode ini.' });
    S().meta.pengaturan = baru;
    db.save();
    catatMasuk(req, 'master-admin', `tindakan Master Admin: pendaftaran → ${baru.pendaftaran}`);
    res.json({ ok: true });
  });

  /* ---------- Catatan masuk & sesi ---------- */
  r.get('/master/log-masuk', (req, res) => {
    const batas = Math.min(300, Math.max(1, Number(req.query.batas) || 150));
    res.json((S().logins || []).slice(-batas).reverse().map((l) => ({
      id: l.id, waktu: new Date(l.t).toISOString(), username: l.username, ip: l.ip, perangkat: l.ua, hasil: l.hasil, berhasil: !gagal(l.hasil),
    })));
  });
  r.get('/master/sesi', (req, res) => {
    const nama = new Map(S().users.map((u) => [u.id, u.username]));
    res.json(sesiBerlaku().sort((a, b) => b.aktif - a.aktif).slice(0, 300).map((s) => ({
      id: s.id, username: nama.get(s.u) || '(dihapus)', ip: s.ip, perangkat: s.ua, dibuat: new Date(s.dibuat).toISOString(),
      terakhirAktif: new Date(s.aktif).toISOString(), lewatMasterAdmin: Boolean(s.lewat),
    })));
  });
  r.post('/master/sesi/cabut', (req, res) => {
    const s = (S().sessions || []).find((x) => x.id === teks(req.isi.id, 64) && !x.dicabut);
    if (!s) return res.status(404).json({ pesan: 'Sesi tidak ditemukan.' });
    s.dicabut = Date.now();
    db.save();
    res.json({ ok: true });
  });

  r.post('/master/sso', (req, res) => {
    const id = teks(req.isi.penggunaId === undefined ? '' : String(req.isi.penggunaId), 40);
    const u = id ? S().users.find((x) => x.id === id && aktif(x)) : S().users.find(aktif);
    if (!u) return res.status(404).json({ pesan: id ? 'Akun tidak ditemukan atau nonaktif.' : 'Linkku belum punya akun aktif.' });
    const token = crypto.randomBytes(32).toString('base64url');
    tokenSso.set(sha(token), { nama: teks(req.isi.nama, 80) || 'Master', penggunaId: u.id, kedaluwarsa: Date.now() + 60e3 });
    res.json({ url: `${origin(req)}/api/sso/${token}`, berlakuDetik: 60, akun: { username: u.username, nama: u.profile.displayName || u.username } });
  });

  return r;
};
