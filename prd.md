# PRD: FELINO AI TERMINAL

**Nama produk:** FELINO AI TERMINAL  
**Nama project:** FELINO CLI  
**Jenis:** AI-powered modular terminal application (TUI)  
**Bahasa:** Rust  
**TUI framework:** Ratatui  
**Versi dokumen:** 1.3  
**Status:** Draft, arsitektur dua core: AI Core dan Plugin Manager  
**Tanggal:** 2026-12-22

## 1. Ringkasan Produk

FELINO AI TERMINAL adalah aplikasi terminal interaktif berbasis Rust. AI Core menjadi pusat pemahaman instruksi dan orkestrasi, sedangkan kemampuan layanan disediakan oleh modul independen. Pengguna dapat bekerja melalui AI atau menjalankan modul secara langsung. Integrasi eksternal menggunakan MCP Client yang mengikuti standar Model Context Protocol.

Prinsip utama:
- AI Core mengelola percakapan, context, provider, dan orkestrasi tool.
- Neon, Firestore, RTDB, Shell, Arduino, dan integrasi lain berada di modul terpisah.
- Plugin Manager menjadi core pengelola seluruh plugin, lifecycle, konfigurasi, dan registry. AI Core dan Plugin Manager adalah dua core utama FELINO.
- Modul dapat diaktifkan atau dinonaktifkan tanpa mengubah AI Core.
- MCP Client menghubungkan FELINO dengan MCP Server eksternal.
- Direct mode dan AI mode harus sama-sama tersedia.

## 2. Tujuan

1. Membuat AI terminal yang ringan dan responsif.
2. Memisahkan AI Core dari implementasi layanan.
3. Menyediakan kontrak modul yang konsisten.
4. Memungkinkan AI menemukan dan menggunakan tool dari modul.
5. Memungkinkan pengguna menjalankan modul tanpa AI.
6. Mendukung integrasi MCP standar.
7. Menjadi fondasi ekosistem plugin FELINO.

## 3. Target Pengguna

- Developer yang bekerja dengan database dan layanan cloud.
- Pengguna terminal Linux, Chromebook Linux, dan SSH.
- Developer IoT dan Arduino.
- Pengguna AI coding assistant.
- Developer yang ingin mengintegrasikan MCP Server.

## 4. Arsitektur

FELINO memiliki tepat dua core utama: **AI Core** dan **Plugin Manager**. Keduanya berdiri sejajar dan memiliki tanggung jawab berbeda. TUI Ratatui dan Command Router adalah infrastruktur aplikasi, bukan core ketiga.

AI Core menangani pemahaman instruksi, context, provider, dan orkestrasi tool. Plugin Manager menangani registry, lifecycle, instalasi, konfigurasi, validasi, izin, serta dispatch plugin. AI Core menggunakan plugin melalui kontrak dan Tool Registry yang disediakan Plugin Manager. Plugin juga tetap dapat dijalankan langsung tanpa AI.

AI Core tidak boleh berisi implementasi khusus Neon, Firestore, RTDB, Shell, atau Arduino.

```text
                 FELINO AI TERMINAL
                         |
                     Ratatui TUI
                         |
                    Command Router
                         |
                   Plugin Manager
                    /          \
                AI Core      Direct Modules
                  |          /   |    \
            AI Provider   Neon RTDB Firestore
                  |             Shell Arduino
             Orchestrator
                  |
              Tool Registry
                  |
              MCP Client
                  |
              MCP Servers
```

### 4.1 AI Core

Tanggung jawab:
- Mengelola percakapan dan context.
- Menghubungkan AI model provider melalui adapter.
- Memahami prompt pengguna.
- Membaca daftar tool yang tersedia.
- Memilih dan mengorkestrasi pemanggilan tool.
- Mengembalikan hasil tool ke percakapan.
- Meminta persetujuan sebelum aksi sensitif.

### 4.2 Plugin Manager

Tanggung jawab:
- Registrasi dan validasi modul.
- Mengelola lifecycle modul.
- Menyediakan daftar command, tool, dan capability.
- Mengaktifkan atau menonaktifkan modul.
- Meneruskan command dan tool call ke modul yang tepat.
- Mengisolasi kegagalan modul agar aplikasi utama tetap berjalan.

### 4.3 Modul Native

| Modul | Fungsi |
|---|---|
| Neon | Koneksi dan query PostgreSQL pada Neon |
| Firestore | Operasi collection dan document |
| RTDB | Operasi Firebase Realtime Database |
| Shell | Eksekusi command shell dengan kebijakan keamanan |
| Arduino | Workflow pengembangan dan komunikasi perangkat |

Setiap modul memiliki konfigurasi, command, metadata, capability, dan tool sendiri. Modul dapat digunakan melalui Direct mode atau dipanggil AI melalui Tool Registry.

### 4.4 MCP Client

MCP adalah modul integrasi eksternal, bukan pengganti modul native. FELINO bertindak sebagai MCP Client/Host dan MCP Server eksternal menyediakan kemampuan.

Fitur MCP:
- Menambah, mengubah, mengaktifkan, dan memutus konfigurasi server.
- Transport stdio.
- Transport Streamable HTTP.
- Kompatibilitas HTTP+SSE lama bila diperlukan dan didukung.
- Initialization dan capability negotiation.
- Discovery tools, resources, dan prompts.
- Eksekusi tool dan pembacaan resource.
- Pemetaan MCP tools ke AI Tool Registry.
- Penanganan timeout, notifikasi, dan koneksi terputus.

## 5. Teknologi

| Komponen | Teknologi |
|---|---|
| Bahasa | Rust |
| TUI | Ratatui |
| Terminal backend | Crossterm |
| Async runtime | Tokio |
| Serialisasi | Serde |
| Konfigurasi | TOML |
| Logging | tracing |
| AI | Provider adapter melalui HTTP API |
| MCP | Implementasi protokol MCP untuk Rust |

Versi dependency ditetapkan dan dikunci saat implementasi. Pilih crate MCP yang aktif dan sesuai spesifikasi protokol yang ditargetkan.

## 6. Kontrak Modul

Setiap modul mengikuti kontrak internal berbasis Rust trait dengan konsep:
- id, name, version, dan description.
- daftar command dan capability.
- daftar tool yang dapat dipanggil AI.
- kebutuhan konfigurasi.
- initialize untuk inisialisasi.
- execute untuk menjalankan command atau tool.
- shutdown untuk penghentian aman.

Gunakan trait internal dan modul dalam satu repository untuk versi awal. Dynamic library atau plugin binary pihak ketiga tidak menjadi persyaratan versi 1.0. Modul dapat dipisah menjadi crate tersendiri ketika diperlukan.

## 7. Navigasi TUI

Semua navigasi utama menggunakan karakter slash (/), bukan kombinasi Alt atau Ctrl yang dapat berbeda antar-terminal.

Command awal:
- /ai
- /neon
- /firestore
- /rtdb
- /shell
- /arduino
- /mcp
- /help
- /clear
- /exit

Ketika pengguna mengetik slash, tampilkan command palette yang mendukung pencarian dan navigasi keyboard.

### Tampilan

- Tema terminal modern dengan dasar gelap.
- Panel output dan input prompt di bagian bawah.
- Indikator status AI dan koneksi modul.
- Warna konsisten untuk informasi, sukses, warning, dan error.
- Animasi loading ringan.
- Status proses dan perpindahan mode.
- Clear screen tidak menghapus context percakapan.
- Tetap terbaca pada terminal dengan dukungan warna terbatas.

## 8. Alur Penggunaan

### AI mode

1. Pengguna memilih /ai.
2. Pengguna memasukkan prompt.
3. AI Core memproses prompt dan context.
4. AI membaca tool yang tersedia pada Tool Registry.
5. AI memilih tool dari modul yang relevan.
6. FELINO menerapkan kebijakan persetujuan.
7. Modul menjalankan operasi dan mengembalikan hasil.
8. AI menyampaikan hasil kepada pengguna.

### Direct mode

1. Pengguna memilih modul melalui slash command.
2. Command Router mengaktifkan mode modul.
3. Pengguna menjalankan perintah modul secara langsung.
4. Modul memproses permintaan dan menampilkan hasil.

### MCP mode

1. Pengguna membuka /mcp.
2. Pengguna memilih atau menambahkan server.
3. MCP Client melakukan initialization.
4. FELINO menemukan tools, resources, dan prompts.
5. Pengguna meninjau dan mengizinkan capability server.
6. Tool yang diizinkan didaftarkan ke AI Tool Registry.
7. AI dapat menggunakan tool sesuai kebijakan persetujuan.

## 9. Keamanan

- Jangan menyimpan API key atau credential dalam source code.
- Gunakan Secret Manager/OS credential store sebagai penyimpanan utama credential. Environment variable dan file .env menjadi opsi konfigurasi untuk provider atau lingkungan development.
- Jangan menampilkan secret pada layar atau log.
- Aksi yang mengubah atau menghapus data memerlukan persetujuan.
- Shell module harus memiliki kebijakan izin dan konfirmasi.
- MCP Server dan output eksternal tidak otomatis tepercaya.
- Pengguna dapat meninjau server dan tool sebelum mengaktifkannya.
- Terapkan timeout dan batas ukuran output tool.
- Validasi input dan output setiap modul.
- Instruksi dari resource atau output eksternal tidak boleh melewati kebijakan keamanan FELINO.

## 10. Konfigurasi

Direktori konfigurasi yang disarankan:

```text
~/.config/felino/
├── config.toml
├── providers.toml
├── modules.toml
├── .env                 # opsi fallback untuk environment secrets
├── mcp/
│   └── servers.toml     # metadata server, tanpa token rahasia
└── logs/
```

Contoh konfigurasi:

```toml
[app]
theme = "dark"
default_mode = "ai"

[ai]
provider = "openrouter"

[modules]
neon = true
firestore = true
rtdb = true
shell = true
arduino = false
mcp = true
```

Credential tidak ditulis langsung ke konfigurasi biasa.

## 11. Kebutuhan Fungsional

| ID | Kebutuhan | Prioritas |
|---|---|---|
| FR-01 | TUI Ratatui sebagai antarmuka utama | Must |
| FR-02 | Command palette berbasis slash | Must |
| FR-03 | AI Core terpisah dari modul | Must |
| FR-04 | Adapter beberapa AI provider | Must |
| FR-05 | Plugin Manager dan kontrak plugin | Must |
| FR-06 | Direct mode untuk modul | Must |
| FR-07 | Tool Registry dan AI orchestration | Must |
| FR-08 | Persetujuan tool call sensitif | Must |
| FR-09 | MCP stdio transport | Must |
| FR-10 | MCP Streamable HTTP transport | Must |
| FR-11 | Discovery tools, resources, prompts MCP | Must |
| FR-12 | Konfigurasi dan manajemen MCP Server | Must |
| FR-13 | Neon module | Should |
| FR-14 | Firestore module | Should |
| FR-15 | RTDB module | Should |
| FR-16 | Shell module | Should |
| FR-17 | Arduino module | Could |
| FR-18 | Animasi loading ringan | Should |
| FR-19 | Logging dan diagnostic | Must |
| FR-20 | Discord webhook untuk laporan perpindahan mode | Could |

## 12. Kebutuhan Non-Fungsional

- Penggunaan memori dan CPU efisien.
- Responsif pada Linux dan SSH.
- Operasi asynchronous tidak membekukan UI.
- Kegagalan satu modul tidak menghentikan aplikasi.
- Modul dapat diuji secara independen.
- Mendukung perubahan ukuran terminal.
- Mendukung terminal dengan warna terbatas.
- Memiliki unit test dan integration test.

## 13. Struktur Project Awal

```text
felino/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── config.example.toml
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── core/
│   │   ├── ai.rs
│   │   ├── provider.rs
│   │   ├── context.rs
│   │   ├── orchestrator.rs
│   │   ├── tool_registry.rs
│   │   └── approval.rs
│   ├── module_manager/
│   │   ├── registry.rs
│   │   ├── lifecycle.rs
│   │   └── dispatcher.rs
│   ├── tui/
│   │   ├── layout.rs
│   │   ├── menu.rs
│   │   ├── input.rs
│   │   ├── chat.rs
│   │   └── theme.rs
│   └── config/
├── modules/
│   ├── neon/
│   ├── firestore/
│   ├── rtdb/
│   ├── shell/
│   ├── arduino/
│   └── mcp/
│       ├── client.rs
│       ├── manager.rs
│       ├── transport/
│       ├── tools.rs
│       ├── resources.rs
│       └── prompts.rs
└── tests/
```

Struktur ini merupakan pemisahan logis dalam satu repository untuk versi awal. Modul dapat menjadi crate terpisah bila kompleksitas meningkat.

## 14. Tahapan Pengembangan

### Phase 1: Foundation
- Membuat project Rust dan konfigurasi build.
- Menyiapkan Ratatui, Crossterm, Tokio, dan logging.
- Membuat layout TUI dan command palette slash.

### Phase 2: Modular Core
- Menentukan Rust trait untuk kontrak modul.
- Membuat Plugin Manager dan lifecycle plugin.
- Membuat registry command dan tool.
- Membuat modul contoh untuk validasi arsitektur.

### Phase 3: AI Core
- Membuat provider adapter.
- Membuat context manager.
- Membuat Tool Registry dan orchestrator.
- Menghubungkan AI dengan modul contoh.
- Menambahkan approval flow.

### Phase 4: MCP Client
- Implementasi initialization dan capability negotiation.
- Implementasi stdio dan Streamable HTTP.
- Discovery tools, resources, dan prompts.
- Integrasi MCP tools dengan AI Core.
- Manajemen konfigurasi dan status server.

### Phase 5: Native Modules
- Neon.
- Firestore.
- RTDB.
- Shell.
- Arduino sebagai pengembangan lanjutan.

### Phase 6: Stabilization
- Unit test dan integration test.
- Pengujian Linux, SSH, dan terminal berbeda.
- Pengujian perangkat dengan sumber daya terbatas.
- Dokumentasi instalasi dan penggunaan.

## 15. Kriteria Penerimaan

Versi awal diterima apabila:
1. FELINO berjalan sebagai TUI Rust.
2. Menu dapat dibuka dengan slash command.
3. AI Core terhubung ke minimal satu provider.
4. Plugin dapat didaftarkan melalui Plugin Manager.
5. Modul dapat dijalankan secara langsung.
6. AI dapat menemukan dan memanggil tool modul.
7. Tool call sensitif meminta persetujuan.
8. MCP Client dapat terhubung melalui stdio.
9. MCP Client dapat terhubung melalui Streamable HTTP.
10. MCP tools, resources, dan prompts dapat ditemukan.
11. Kegagalan modul tidak menghentikan aplikasi.
12. TUI tetap responsif selama operasi asynchronous.

## 16. Di Luar Scope Versi 1.0

- GUI desktop.
- Marketplace plugin online.
- Dynamic loading binary pihak ketiga.
- Sinkronisasi konfigurasi antarperangkat.
- Sistem multi-agent kompleks.
- Eksekusi semua tool tanpa persetujuan.
- Arduino IDE lengkap.

## 17. Keputusan Arsitektur

1. Rust adalah bahasa utama dan Ratatui adalah framework TUI.
2. AI Core menjadi pusat pemahaman prompt dan orkestrasi.
3. Implementasi layanan ditempatkan pada modul independen.
4. Plugin Manager mengelola plugin dan menyediakan akses plugin untuk AI Core maupun Direct mode.
5. Setiap modul mengikuti kontrak internal berbasis trait.
6. MCP Client mengikuti standar MCP untuk integrasi eksternal.
7. Direct mode dan AI mode sama-sama didukung.
8. Navigasi utama menggunakan slash command.
9. Prioritas versi pertama adalah modularitas, keamanan, stabilitas, dan efisiensi.

## 18. Configuration Manager dan Secret Management

FELINO menyediakan satu sistem konfigurasi terpusat agar pengguna tidak perlu mengedit banyak file secara manual. Configuration Manager membaca konfigurasi aplikasi, provider AI, modul, dan MCP Server, sementara Secret Manager menangani credential secara terpisah.

### 18.1 Jenis konfigurasi dan lokasi penyimpanan

| Data | Penyimpanan utama | Alternatif |
|---|---|---|
| Tema, layout, preferensi aplikasi | config.toml | - |
| Provider AI, model, endpoint | providers.toml | - |
| Status modul aktif/nonaktif | modules.toml | - |
| MCP Server name, URL, transport | mcp/servers.toml | - |
| AI API key | OS credential store / Secret Manager | Environment variable atau .env |
| Database URL dan password | OS credential store / Secret Manager | Environment variable atau .env |
| MCP bearer token / OAuth secret | OS credential store / Secret Manager | Environment variable untuk deployment |
| Firebase credential | OS credential store / Secret Manager | File credential dengan permission ketat bila diperlukan |

Secret tidak boleh disimpan sebagai plaintext di config.toml, providers.toml, modules.toml, atau servers.toml.

### 18.2 Dukungan .env

FELINO mendukung file .env sebagai opsi praktis, terutama untuk development, penggunaan lokal sederhana, dan environment yang belum memiliki OS credential store.

Ketentuan:
- Lokasi default: ~/.config/felino/.env.
- Mendukung environment variable yang sudah disediakan oleh sistem.
- Environment variable sistem memiliki prioritas lebih tinggi daripada nilai di file .env.
- File .env harus memiliki permission terbatas, misalnya 0600 pada Linux.
- File .env tidak boleh dibuat di repository project secara otomatis.
- Sediakan .env.example yang hanya berisi nama variabel dan placeholder, tanpa credential asli.
- Jangan pernah menampilkan nilai secret di TUI, log, diagnostic report, atau error message.
- Pengguna dapat memilih Secret Manager, environment variable, atau .env melalui Setup Wizard.
- Jika OS credential store tersedia, rekomendasikan penyimpanan tersebut untuk penggunaan sehari-hari.

Contoh .env.example:

```dotenv
FELINO_AI_API_KEY=
FELINO_NEON_DATABASE_URL=
FELINO_FIREBASE_CREDENTIALS=
```

Nama variabel untuk modul tambahan harus memiliki prefix yang konsisten, misalnya FELINO_NEON_ atau FELINO_MCP_.

### 18.3 Secret Manager

Secret Manager menyediakan abstraksi penyimpanan credential agar modul tidak membaca atau mengelola secret secara langsung dari file konfigurasi.

Tanggung jawab:
- Menyimpan dan mengambil secret berdasarkan key atau reference.
- Mengintegrasikan OS credential store bila tersedia.
- Menyediakan fallback environment variable dan .env.
- Menyembunyikan nilai secret dari tampilan dan log.
- Mendukung penghapusan dan rotasi credential.
- Memberikan error yang aman tanpa membocorkan nilai credential.

Modul menerima secret melalui interface yang disediakan aplikasi, bukan dengan membaca file .env sendiri.

## 19. Interactive Setup Wizard

FELINO menyediakan dialog interaktif berbasis Ratatui ketika pengguna memasang, mengonfigurasi, atau mengaktifkan modul. Setup Wizard membantu pengguna mengisi kebutuhan konfigurasi tanpa harus mengedit file secara manual.

### 19.1 Siklus instalasi modul

Gunakan alur berikut:

```text
Install
   |
Configure
   |
Validate
   |
Enable
   |
Ready
```

Install tidak otomatis berarti modul langsung aktif. Pengguna harus menyelesaikan konfigurasi dan validasi terlebih dahulu, kecuali modul memang tidak membutuhkan konfigurasi.

### 19.2 Tahapan Setup Wizard

1. **Module information:** menampilkan nama, versi, deskripsi, dan kebutuhan modul.
2. **Configuration:** menampilkan form sesuai configuration schema modul.
3. **Secret input:** meminta credential dengan input tersembunyi dan menentukan lokasi penyimpanan.
4. **Validation:** menguji format konfigurasi dan koneksi bila memungkinkan.
5. **Review:** menampilkan ringkasan konfigurasi tanpa memperlihatkan secret.
6. **Enable:** meminta konfirmasi sebelum modul diaktifkan.
7. **Result:** menampilkan status berhasil atau alasan kegagalan yang aman.

Pengguna dapat membatalkan wizard. Credential yang belum berhasil disimpan harus dibersihkan dari state sementara.

### 19.3 Contoh command

- /install neon
- /install firestore
- /install mcp
- /configure neon
- /configure ai
- /enable neon
- /disable neon
- /remove neon
- /mcp add

Command dapat memunculkan dialog wizard yang sesuai. Untuk modul bawaan yang sudah tersedia di binary, proses install dapat berarti konfigurasi dan aktivasi modul. Untuk plugin eksternal di masa mendatang, proses instalasi paket harus melalui mekanisme distribusi dan verifikasi terpisah.

### 19.4 Validasi koneksi

Validator modul dapat memeriksa:
- Kelengkapan field wajib.
- Format URL dan endpoint.
- Ketersediaan credential.
- Koneksi jaringan.
- Autentikasi dan izin akses.
- Kompatibilitas versi protokol bila relevan.

Kegagalan validasi tidak boleh mengaktifkan modul secara otomatis. Pesan error harus menjelaskan masalah tanpa menampilkan credential.

## 20. Kebutuhan Fungsional Tambahan

| ID | Kebutuhan | Prioritas |
|---|---|---|
| FR-21 | Configuration Manager terpusat | Must |
| FR-22 | Dukungan environment variable dan .env | Must |
| FR-23 | Secret Manager dengan abstraksi credential store | Must |
| FR-24 | Setup Wizard berbasis Ratatui | Must |
| FR-25 | Siklus Install → Configure → Validate → Enable | Must |
| FR-26 | Form konfigurasi berdasarkan schema modul | Should |
| FR-27 | Validasi koneksi sebelum modul diaktifkan | Must |
| FR-28 | Command configure, enable, disable, dan remove | Should |
| FR-29 | Redaksi secret dari log dan diagnostic output | Must |

## 21. Struktur Project Tambahan

Tambahkan komponen berikut ke struktur project:

```text
src/
├── config/
│   ├── manager.rs
│   ├── loader.rs
│   ├── env.rs
│   └── schema.rs
├── secrets/
│   ├── mod.rs
│   ├── manager.rs
│   ├── provider.rs
│   └── redaction.rs
└── installer/
    ├── mod.rs
    ├── wizard.rs
    ├── validator.rs
    └── setup.rs
```

Struktur ini menunjukkan tanggung jawab logis. Implementasi dapat disesuaikan saat dependency dan batas antar-crate ditetapkan.

## 22. Kriteria Penerimaan Tambahan

1. Pengguna dapat mengatur provider dan modul melalui file konfigurasi atau Setup Wizard.
2. FELINO dapat membaca environment variable dan file .env sesuai urutan prioritas.
3. Secret tidak muncul dalam tampilan, log, atau diagnostic output.
4. Pengguna dapat memilih lokasi penyimpanan credential yang didukung.
5. Pengguna dapat memasang atau menyiapkan modul melalui command slash.
6. Wizard memisahkan install, configure, validate, dan enable.
7. Modul yang gagal divalidasi tidak diaktifkan.
8. Pengguna dapat mengubah konfigurasi tanpa mengedit source code.
9. Pembatalan wizard tidak meninggalkan secret sementara.

## 23. Keputusan Arsitektur Tambahan

1. Configuration Manager menjadi pintu akses konfigurasi bagi seluruh modul.
2. Secret Manager memisahkan credential dari konfigurasi biasa.
3. .env didukung sebagai fallback, bukan satu-satunya tempat penyimpanan secret.
4. Setup Wizard menggunakan Ratatui dan schema konfigurasi modul.
5. Siklus modul adalah Install → Configure → Validate → Enable.
6. Modul tidak boleh membaca file credential secara mandiri; akses secret melalui interface aplikasi.
7. Plugin eksternal yang dapat diunduh atau dieksekusi dinamis berada di luar scope versi 1.0 dan memerlukan desain keamanan tersendiri.

## 24. Arsitektur Final: Dua Core Utama

Keputusan ini menjadi dasar arsitektur FELINO AI TERMINAL versi 1.0 dan menggantikan penyebutan Module Manager sebagai core terpisah.

### 24.1 Dua core

**1. AI Core**
- Mengelola percakapan, prompt, dan context.
- Mengelola adapter AI provider dan pemilihan model.
- Memahami permintaan pengguna.
- Mengakses daftar capability dan tool yang tersedia.
- Mengorkestrasi pemanggilan plugin.
- Mengelola alur persetujuan dan penyajian hasil.

**2. Plugin Manager**
- Menyediakan plugin registry dan kontrak plugin.
- Mengelola install, configure, validate, enable, disable, update, dan remove.
- Mengelola lifecycle dan status plugin.
- Mengelola konfigurasi plugin melalui Configuration Manager.
- Mengelola akses credential melalui Secret Manager.
- Mengelola permission dan kebijakan eksekusi plugin.
- Menyediakan command, capability, dan tool untuk AI Core.
- Menjalankan dispatch plugin untuk AI mode maupun Direct mode.
- Menangani kegagalan plugin agar tidak menjatuhkan aplikasi utama.

### 24.2 Infrastruktur aplikasi

Komponen berikut bukan core tambahan:
- **Ratatui TUI:** antarmuka terminal.
- **Command Router:** meneruskan input pengguna ke AI Core, Plugin Manager, atau perintah aplikasi.
- **Configuration Manager:** layanan konfigurasi yang digunakan Plugin Manager dan AI Core.
- **Secret Manager:** layanan credential yang digunakan melalui interface terkontrol.

### 24.3 Semua layanan lain adalah plugin

Neon, Firestore, Firebase RTDB, Shell, Arduino, dan MCP Client diperlakukan sebagai plugin. Plugin Manager mengelolanya dengan kontrak yang konsisten.

Plugin memiliki dua jalur penggunaan:
1. **Direct mode:** pengguna memilih plugin melalui slash command dan menjalankan perintah secara langsung. AI Core tidak wajib aktif.
2. **AI mode:** AI Core memilih tool yang disediakan plugin melalui registry, kemudian Plugin Manager melakukan dispatch dan menerapkan kebijakan izin.

### 24.4 Diagram arsitektur final

```text
                 FELINO AI TERMINAL
                         |
                  Ratatui TUI
                         |
                   Command Router
                         |
             +-----------+-----------+
             |                       |
          AI Core              Plugin Manager
             |                       |
       Provider Adapter        Plugin Registry
       Context Manager         Lifecycle Manager
       AI Orchestrator          Installer / Setup
       AI Tool Caller           Config / Secrets
             |                  Permissions
             |                  Command Dispatcher
             +-----------+-----------+
                         |
                  Plugin Interface
                         |
       +---------+---------+---------+---------+
       |         |         |         |         |
      Neon   Firestore    RTDB     Shell    Arduino
                         |
                    MCP Client
                         |
                    MCP Servers
```

### 24.5 Prinsip batas tanggung jawab

- AI Core tidak mengelola instalasi atau lifecycle plugin.
- Plugin Manager tidak bergantung pada AI Core untuk menjalankan plugin.
- Plugin dapat berjalan tanpa koneksi AI provider.
- AI Core hanya memanggil capability yang didaftarkan dan diizinkan.
- Semua plugin mengikuti kontrak internal yang sama.
- Versi 1.0 menggunakan implementasi plugin berbasis Rust trait dalam satu repository atau crate internal. Dynamic loading binary eksternal tetap di luar scope.
- MCP Client adalah plugin integrasi yang menghubungkan FELINO ke MCP Server eksternal, bukan core ketiga.

### 24.6 Kriteria penerimaan arsitektur

1. Aplikasi memiliki dua core utama: AI Core dan Plugin Manager.
2. Plugin Manager dapat mengaktifkan dan menjalankan plugin tanpa AI Core.
3. AI Core dapat menemukan plugin tools melalui registry.
4. Plugin dapat digunakan melalui Direct mode maupun AI mode.
5. Install, konfigurasi, validasi, permission, dan lifecycle plugin dikelola Plugin Manager.
6. TUI dan Command Router tetap menjadi lapisan infrastruktur.
7. Plugin yang gagal tidak menghentikan AI Core, Plugin Manager, atau aplikasi utama.

## 25. Dokumentasi Pendamping

Dokumentasi perilaku agent dan skill plugin disimpan terpisah agar mudah dirawat:

- **agent.md** — peran, batasan, dan alur kerja AI Core (agent) FELINO.
- **skill.md** — daftar skill/plugin yang tersedia, command, tool, dan kebijakan persetujuan.

Kedua dokumen ini melengkapi PRD ini dan harus diperbarui ketika menambah atau mengubah plugin.

---

**Dokumen:** FELINO AI TERMINAL PRD  
**Versi:** 1.3  
**Status:** Draft arsitektur dua core untuk implementasi