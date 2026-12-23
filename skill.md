# SKILL: FELINO AI TERMINAL

Dokumen ini menjelaskan **skill** (kemampuan plugin) yang tersedia di FELINO AI TERMINAL. Skill adalah kemampuan yang didaftarkan oleh Plugin Manager dan dapat dipanggil melalui Direct mode maupun AI mode. Lihat `agent.md` untuk perilaku AI Core.

## 1. Konsep Skill

- Setiap skill adalah implementasi trait `Plugin` (Rust) dalam satu repository.
- Skill memiliki `id`, `name`, `version`, `description`, `commands`, `capabilities`, dan `tools`.
- Skill didaftarkan ke `PluginRegistry` dan dikelola lifecycle-nya: Install → Configure → Validate → Enable.
- Skill yang tidak diaktifkan tidak muncul di Tool Registry.
- Skill dapat berjalan tanpa AI Core (Direct mode).

## 2. Skill yang Tersedia

### 2.1 neon (Neon PostgreSQL)

- **Fungsi:** Koneksi dan query PostgreSQL pada Neon.
- **Command:** `/neon`
- **Status awal:** enabled secara default setelah validasi.
- **Tool sensitif:** query yang mengubah/menghapus data memerlukan persetujuan.

### 2.2 firestore (Firestore)

- **Fungsi:** Operasi collection dan document.
- **Command:** `/firestore`
- **Status awal:** enabled secara default setelah validasi.

### 2.3 rtdb (Firebase Realtime Database)

- **Fungsi:** Operasi Firebase Realtime Database.
- **Command:** `/rtdb`
- **Status awal:** enabled secara default setelah validasi.

### 2.4 shell (Shell)

- **Fungsi:** Eksekusi command shell dengan kebijakan keamanan.
- **Command:** `/shell`
- **Status awal:** enabled secara default setelah validasi.
- **Tool sensitif:** semua eksekusi shell memerlukan persetujuan.

### 2.5 arduino (Arduino)

- **Fungsi:** Workflow pengembangan dan komunikasi perangkat.
- **Command:** `/arduino`
- **Status awal:** disabled secara default (Could).

### 2.6 mcp (MCP Client)

- **Fungsi:** Integrasi dengan MCP Server eksternal (stdio, Streamable HTTP).
- **Command:** `/mcp`
- **Status awal:** enabled secara default setelah validasi.
- **Capability:** discovery tools, resources, prompts; pemetaan ke Tool Registry.

## 3. Mode Penggunaan

### 3.1 Direct mode

Pengguna memilih skill melalui slash command, lalu menjalankan perintah langsung. AI Core tidak wajib aktif.

Contoh:
```
/neon <perintah>
/shell <perintah>
```

### 3.2 AI mode

AI Core memilih tool dari Tool Registry, lalu Plugin Manager melakukan dispatch. Persetujuan diterapkan sesuai kebijakan.

## 4. Kebijakan Persetujuan (Approval)

- Tool dengan flag `sensitive = true` memerlukan persetujuan pengguna (`y`/`n`).
- Shell selalu dianggap sensitif.
- Operasi yang mengubah atau menghapus data memerlukan persetujuan.
- MCP tool eksternal tidak otomatis tepercaya; tinjau sebelum mengaktifkan.

## 5. Menambah Skill Baru

1. Buat modul yang mengimplementasikan trait `Plugin`.
2. Daftarkan di `PluginRegistry` saat startup (`app.rs`).
3. Tambahkan command ke palette (`tui/menu.rs`).
4. Tambahkan ke dokumentasi ini dan `prd.md`.

## 5.0 Aturan Database dan Schema

- Jika prompt tidak menyebut Neon, gunakan SQLite; jika menyebut Neon, gunakan Neon/Postgres.
- Penamaan tabel mengikuti gaya Odoo (mis. res_partner, sale_order), tetapi jangan buat modul Odoo.
- Saat membuat database, tampilkan DDL.
- Jika menyebut Neon, gunakan Neon/Postgres.
- Saat diminta membuat schema, jangan eksekusi langsung ke database; buat di kode/file.

## 5.1 Gaya HTML

- Mobile-first, minimalis, modern.
- Tabel mengikuti gaya Odoo: grid bersih, header tegas, zebra rows, spasi rapat.
- Gunakan CSS vanilla (tanpa framework).

## 6. Batasan

- Versi 1.0 hanya mendukung plugin berbasis Rust trait dalam satu repository.
- Dynamic loading binary pihak ketiga berada di luar scope.
- Skill yang gagal divalidasi tidak diaktifkan.

---

**Dokumen:** FELINO SKILL  
**Versi:** 1.0