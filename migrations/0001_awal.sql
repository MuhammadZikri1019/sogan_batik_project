CREATE EXTENSION IF NOT EXISTS pgcrypto;
-- tabel utama, nama sama dengan mind map
CREATE TABLE pengguna(id BIGSERIAL PRIMARY KEY, nama TEXT NOT NULL, email TEXT UNIQUE NOT NULL, sandi_hash TEXT NOT NULL,
  peran TEXT NOT NULL CHECK (peran IN ('admin','pemilik','staf','host')), aktif BOOLEAN NOT NULL DEFAULT true);
CREATE TABLE akun_sosial(id BIGSERIAL PRIMARY KEY, platform TEXT NOT NULL, nama_akun TEXT NOT NULL,
  token_terenkripsi BYTEA, kedaluwarsa TIMESTAMPTZ, status TEXT NOT NULL DEFAULT 'belum terhubung', UNIQUE(platform, nama_akun));
CREATE TABLE produk(id BIGSERIAL PRIMARY KEY, nama TEXT NOT NULL, jenis_batik TEXT NOT NULL CHECK (jenis_batik IN ('tulis','cap','printing')),
  harga BIGINT NOT NULL, tautan TEXT, foto TEXT);
CREATE TABLE media(id BIGSERIAL PRIMARY KEY, lokasi_file TEXT NOT NULL, tipe TEXT NOT NULL, rasio TEXT, durasi INT, ukuran BIGINT NOT NULL,
  judul TEXT, keterangan_izin TEXT NOT NULL);
CREATE TABLE konten(id BIGSERIAL PRIMARY KEY, caption TEXT NOT NULL, produk_id BIGINT REFERENCES produk, pembuat_id BIGINT NOT NULL REFERENCES pengguna,
  penyetuju_id BIGINT REFERENCES pengguna, status TEXT NOT NULL DEFAULT 'draf', catatan TEXT, dibuat_pada TIMESTAMPTZ NOT NULL DEFAULT now());
CREATE TABLE konten_media(konten_id BIGINT REFERENCES konten ON DELETE CASCADE, media_id BIGINT REFERENCES media, PRIMARY KEY(konten_id, media_id));
CREATE TABLE tugas_kirim(id BIGSERIAL PRIMARY KEY, konten_id BIGINT NOT NULL REFERENCES konten, akun_id BIGINT NOT NULL REFERENCES akun_sosial,
  caption_khusus TEXT, jadwal TIMESTAMPTZ NOT NULL, status TEXT NOT NULL DEFAULT 'menunggu', percobaan INT NOT NULL DEFAULT 0,
  id_posting TEXT, tautan TEXT, galat TEXT, UNIQUE(konten_id, akun_id));
CREATE TABLE sesi_live(id BIGSERIAL PRIMARY KEY, judul TEXT NOT NULL, host_id BIGINT NOT NULL REFERENCES pengguna,
  mulai TIMESTAMPTZ, selesai TIMESTAMPTZ, rekaman TEXT);
CREATE TABLE tujuan_live(id BIGSERIAL PRIMARY KEY, sesi_id BIGINT NOT NULL REFERENCES sesi_live, akun_id BIGINT NOT NULL REFERENCES akun_sosial,
  url_rtmp TEXT NOT NULL, stream_key_terenkripsi BYTEA NOT NULL, status TEXT NOT NULL DEFAULT 'siap', galat TEXT);
CREATE TABLE log_aktivitas(id BIGSERIAL PRIMARY KEY, pengguna_id BIGINT REFERENCES pengguna, aksi TEXT NOT NULL, waktu TIMESTAMPTZ NOT NULL DEFAULT now());
-- tabel pendukung
CREATE TABLE sesi_login(token TEXT PRIMARY KEY, pengguna_id BIGINT NOT NULL REFERENCES pengguna, habis TIMESTAMPTZ NOT NULL);
CREATE TABLE gagal_login(email TEXT NOT NULL, waktu TIMESTAMPTZ NOT NULL DEFAULT now());
CREATE TABLE pengumuman(id BIGSERIAL PRIMARY KEY, isi TEXT NOT NULL, dibuat TIMESTAMPTZ NOT NULL DEFAULT now());
CREATE TABLE anggota(id BIGSERIAL PRIMARY KEY, nama TEXT NOT NULL, jabatan TEXT NOT NULL, tugas TEXT NOT NULL);
CREATE TABLE pengaturan(kunci TEXT PRIMARY KEY, nilai TEXT NOT NULL);
