# Felino

Felino adalah aplikasi TUI (terminal user interface) berbasis Rust.

## Kebutuhan

- Rust (edisi 2021)
- Terminal yang mendukung warna

## Build

```bash
cargo build --release
```

## Jalankan

```bash
cargo run
```

## Konfigurasi

Buat file `.env` di folder konfigurasi atau direktori kerja. Variabel yang dipakai:

- `FELINO_NEON_DATABASE_URL`, `NEON_DATABASE_URL`, atau `DATABASE_URL`: koneksi Neon (Postgres).
- `FELINO_NEON_SCHEMA`: schema Neon yang dipilih (disimpan otomatis saat memilih schema).

## Modul Neon

Di TUI, gunakan perintah:

- `/neon`: membuka pemilih schema.
- `/neon <SQL>`: menjalankan SQL read-only (SELECT, SHOW, EXPLAIN, WITH, TABLE, VALUES).
- `ls` pada mode Neon: menampilkan daftar tabel pada schema terpilih.

Hasil SQL ditampilkan sebagai tabel rapi dengan warna. Gunakan PageUp/PageDown untuk scroll vertikal dan Shift+Left/Shift+Right untuk scroll horizontal.

## Build otomatis

Workflow GitHub Actions tersedia di `.github/workflows/build.yml` untuk build Linux x86_64 dan Termux aarch64.
