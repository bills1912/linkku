/**
 * KENDALI FITUR — fitur Linkku yang bisa dinyalakan/dimatikan dari Master Admin (fitur protokol 'kendali-fitur'),
 * untuk semua atau per pengguna. Penilaian sama dengan aplikasi lain: pengecualian paling khusus menang,
 * bila seimbang "nonaktif" menang, tanpa pengecualian yang cocok → nilai `aktif` fitur itu.
 */
const KODE_GALAT = 'FITUR_NONAKTIF';

const skor = (p) => (p.penggunaId != null ? 4 : 0) + (p.satkerId != null ? 2 : 0) + (p.peran ? 1 : 0);
const cocok = (p, k) => (p.satkerId == null || p.satkerId === k.satkerId) && (!p.peran || p.peran === k.peran)
  && (p.penggunaId == null || String(p.penggunaId) === String(k.penggunaId ?? ''));

function aktifUntuk(a, k) {
  if (!a) return true;
  let terbaik = -1, hasil = a.aktif;
  for (const p of a.pengecualian || []) {
    if (!cocok(p, k)) continue;
    const s = skor(p);
    if (s > terbaik) { terbaik = s; hasil = p.aktif; } else if (s === terbaik && !p.aktif) hasil = false;
  }
  return hasil;
}

function buatKendali({ katalog, cakupan, baca, tulis }) {
  const kode = new Set(katalog.map((f) => f.kode));
  const semua = () => baca() || {};
  const aktif = (kodeFitur, k) => aktifUntuk(semua()[kodeFitur], k);
  const nonaktif = (k) => katalog.filter((f) => !aktif(f.kode, k)).map((f) => f.kode);
  const fiturRute = (metode, path) => {
    const m = String(metode).toUpperCase();
    return katalog.find((f) => (f.rute || []).some(([mm, pola]) => (mm === '*' || mm === m || (mm === 'UBAH' && m !== 'GET' && m !== 'HEAD')) && pola.test(path)));
  };
  const periksa = (metode, path, k) => {
    const f = fiturRute(metode, path);
    if (!f || aktif(f.kode, k)) return null;
    return { pesan: `Fitur "${f.nama}" sedang dinonaktifkan untuk akun Anda oleh pengelola (Master Admin).`, kode: KODE_GALAT, fitur: f.kode };
  };
  const untukMaster = (peran) => {
    const s = semua();
    return {
      cakupan, peran,
      fitur: katalog.map((f) => {
        const a = s[f.kode] || { aktif: true, pengecualian: [] };
        return { kode: f.kode, nama: f.nama, keterangan: f.keterangan, grup: f.grup, catatan: f.catatan, aktif: a.aktif, pengecualian: a.pengecualian };
      }),
    };
  };
  const simpan = (b, peranSah = []) => {
    if (!b || typeof b !== 'object' || !kode.has(String(b.kode))) throw new Error('Fitur tidak dikenal.');
    if (typeof b.aktif !== 'boolean' || !Array.isArray(b.pengecualian) || b.pengecualian.length > 300) throw new Error('Data tidak valid.');
    const daftar = [], sudah = new Set();
    for (const x of b.pengecualian) {
      if (!x || typeof x.aktif !== 'boolean') throw new Error('Data pengecualian tidak valid.');
      const p = { aktif: x.aktif };
      if (x.satkerId != null) { if (!cakupan.includes('satker') || !Number.isInteger(x.satkerId)) throw new Error('Satker tidak berlaku di aplikasi ini.'); p.satkerId = x.satkerId; }
      if (x.peran) { if (!cakupan.includes('peran') || !peranSah.includes(String(x.peran))) throw new Error(`Peran "${x.peran}" tidak dikenal.`); p.peran = String(x.peran); }
      if (x.penggunaId != null && x.penggunaId !== '') {
        if (!cakupan.includes('pengguna') || !/^[\w.@:-]{1,80}$/.test(String(x.penggunaId))) throw new Error('Pengguna tidak valid.');
        p.penggunaId = x.penggunaId;
      }
      if (p.satkerId == null && !p.peran && p.penggunaId == null) throw new Error('Pengecualian harus menyebut satker, peran, atau pengguna.');
      if (typeof x.label === 'string' && x.label.trim()) p.label = x.label.trim().slice(0, 160);
      const k = `${p.satkerId ?? ''}|${p.peran ?? ''}|${p.penggunaId ?? ''}`;
      if (sudah.has(k)) continue;
      sudah.add(k); daftar.push(p);
    }
    const a = { aktif: b.aktif, pengecualian: daftar };
    tulis({ ...semua(), [b.kode]: a });
    return a;
  };
  return { katalog, cakupan, aktif, nonaktif, periksa, fiturRute, untukMaster, simpan };
}

module.exports = { buatKendali, aktifUntuk, KODE_GALAT };
