# Mode Neon

Mode Neon menjalankan SQL read-only ke database Neon lewat HTTP.

## Konfigurasi

Set salah satu variabel lingkungan:

- `FELINO_NEON_DATABASE_URL`
- `NEON_DATABASE_URL`
- `DATABASE_URL`

Contoh:

```
export DATABASE_URL="postgres://user:pass@host/dbname"
```

## Masuk ke mode Neon

- `/neon` tanpa argumen: ambil daftar schema, lalu pilih dengan panah Atas/Bawah dan Enter.
- `/neon <SQL>`: jalankan SQL langsung.
- Setelah pilih schema, mode berubah ke direct `neon`.

Schema terpilih tampil di footer dan disimpan di `FELINO_NEON_SCHEMA`.

## Perintah dasar

- `ls` — tampilkan nama tabel (schema terpilih atau semua schema non-sistem).
- SQL bebas, contoh: `SELECT * FROM users LIMIT 10;`
- `SHOW search_path;`
- `EXPLAIN SELECT ...;`

## Meta psql

Di prompt Neon, perintah meta berikut didukung:

- `\?` atau `\help` — daftar perintah
- `\l` — daftar database
- `\dn` — daftar schema
- `\dt [pola]` — daftar tabel (`*` jadi wildcard)
- `\d [nama]` — deskripsi kolom tabel
- `\d+ [nama]` — sama seperti `\d`

Contoh: `\dt`, `\d users`, `\dt user*`, `\d public.users`.

## Aturan read-only

Hanya perintah berikut yang diizinkan: `SELECT`, `WITH`, `EXPLAIN`, `SHOW`, `TABLE`, `VALUES`.

Ditolak: write, DDL, multi-statement, dan kata kunci seperti `INSERT`, `UPDATE`, `DELETE`, `DROP`, `ALTER`, `CREATE`, `SET`.

## Tampilan

- Kolom rapi dengan lebar otomatis.
- Header berbeda warna/background.
- Nilai sel multiline diubah jadi spasi agar tabel tetap satu baris.
- Scroll vertikal: PageUp/PageDown.
- Scroll horizontal: Shift+Left/Shift+Right.
- Tanda cursor tampil di input.

## Riwayat input

- Panah Atas/Bawah untuk navigasi riwayat.
- Riwayat disimpan di `~/.config/felino/history.txt`.
"