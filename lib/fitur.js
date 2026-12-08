/**
 * Katalog fitur Linkku yang bisa dinyalakan/dimatikan dari Master Admin (tab "Kendali fitur"),
 * untuk semua atau per pengguna. Ditegakkan di server (auth di server.js) + bagian editor disembunyikan (fiturNonaktif di /api/me).
 */
const db = require('./db');
const { buatKendali } = require('./kendaliFitur');

const KATALOG = [
  { grup: 'Profil', kode: 'avatar', nama: 'Foto profil', rute: [['UBAH', /^\/api\/me\/avatar$/]] },
  { grup: 'Profil', kode: 'sosial', nama: 'Ikon media sosial', rute: [['UBAH', /^\/api\/me\/socials$/]] },
  { grup: 'Tampilan', kode: 'tema', nama: 'Ubah tema, warna, tombol & font', rute: [['UBAH', /^\/api\/me\/theme$/]] },
  { grup: 'Tampilan', kode: 'latar_gambar', nama: 'Gambar latar halaman', rute: [['UBAH', /^\/api\/me\/bg-image$/]] },
  { grup: 'Tautan', kode: 'gambar_tautan', nama: 'Gambar (thumbnail) tautan', rute: [['UBAH', /^\/api\/me\/links\/[^/]+\/thumb$/]] },
  { grup: 'Tautan', kode: 'duplikat', nama: 'Duplikat tautan', rute: [['POST', /^\/api\/me\/links\/[^/]+\/duplicate$/]] },
  { grup: 'Berbagi & data', kode: 'qr', nama: 'Kode QR halaman', keterangan: 'Gambar QR di menu Bagikan.' },
  { grup: 'Berbagi & data', kode: 'analitik', nama: 'Analitik kunjungan & klik', rute: [['GET', /^\/api\/me\/analytics$/]] },
  { grup: 'Akun', kode: 'ubah_akun', nama: 'Ubah username & email', rute: [['PUT', /^\/api\/me\/account$/]] },
  { grup: 'Akun', kode: 'hapus_akun', nama: 'Hapus akun sendiri', rute: [['DELETE', /^\/api\/me$/]] },
];

const kendali = buatKendali({
  katalog: KATALOG, cakupan: ['pengguna'],
  baca: () => db.state.meta.kendaliFitur,
  tulis: (v) => { db.state.meta.kendaliFitur = v; db.save(); },
});

module.exports = { kendali };
