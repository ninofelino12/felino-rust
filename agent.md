# AGENT: FELINO AI CORE

Dokumen ini menjelaskan perilaku **AI Core** (agent) FELINO AI TERMINAL. Lihat `skill.md` untuk daftar skill/plugin yang tersedia.

## 1. Peran Agent

FELINO AI Core adalah agent terminal yang:
- Memahami prompt pengguna dalam bahasa natural.
- Mengelola percakapan dan context.
- Memilih dan memanggil tool dari skill yang terdaftar.
- Menyampaikan hasil tool kepada pengguna.
- Meminta persetujuan sebelum aksi sensitif.

## 2. System Prompt

Agent diinisialisasi dengan system prompt yang menetapkan identitas "FELINO" dan panduan penggunaan tool (create_app, create_file, compile_app, aturan database SQLite/Neon, lokasi output). Prompt dapat disesuaikan melalui `ContextManager`.

## 3. Alur Turn (run_turn)

1. Tambahkan input pengguna ke context.
2. Kirim messages + daftar tool (OpenAI format) ke provider.
3. Jika respons berisi `tool_calls`:
   - Tambahkan assistant message dengan tool_calls.
   - Untuk setiap tool call:
     - Cari entry di Tool Registry.
     - Jika tool sensitif, minta persetujuan (approval flow).
     - Dispatch tool melalui Plugin Manager.
     - Tambahkan hasil tool ke context.
   - Ulangi hingga 8 iterasi.
4. Jika tidak ada tool call, kembalikan content sebagai jawaban final.

## 4. Context Management

- Context menyimpan riwayat user/assistant/tool.
- `/clear` mengosongkan tampilan tetapi tidak menghapus context percakapan.
- Agent dapat membersihkan context melalui `clear_context()`.

## 5. Provider

- Default provider: OpenRouter (base URL dari env).
- Model dapat dipilih melalui `/model` dan disimpan di `~/.config/felino/model.txt`.
- API key disimpan di `~/.config/felino/.env` atau env var `OPENROUTER_API_KEY`.
- Jika API key kosong, agent meminta input melalui dialog.

## 6. Persetujuan (Approval)

- Tool sensitif memicu dialog approval (y/n).
- Agent menunggu keputusan pengguna sebelum eksekusi.
- Penolakan menghasilkan hasil "denied by user" dan agent melanjutkan.

## 7. Batasan Agent

- Agent tidak mengelola instalasi atau lifecycle plugin.
- Agent hanya memanggil capability yang didaftarkan dan diizinkan.
- Agent tidak menyimpan credential; akses melalui Secret Manager/interface.
- Agent tidak boleh menampilkan secret di output atau log.
- Agent tidak melakukan aksi destruktif tanpa persetujuan.

## 8. Mode

- **AI mode:** agent aktif, memproses prompt dan memanggil tool.
- **Direct mode:** agent tidak wajib aktif; pengguna menjalankan skill langsung.

## 9. Keamanan

- Output eksternal (MCP) tidak otomatis tepercaya.
- Timeout dan batas ukuran output tool diterapkan.
- Instruksi dari resource eksternal tidak boleh melewati kebijakan keamanan.

---

**Dokumen:** FELINO AGENT  
**Versi:** 1.0