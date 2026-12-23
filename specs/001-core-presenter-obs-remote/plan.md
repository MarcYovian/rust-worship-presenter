# Implementation Plan: Core Worship Presenter, OBS Overlay & Mobile Remote (MVP)

**Feature ID:** 001-core-presenter-obs-remote
**Date:** 2026-12-20
**Spec Reference:** `specs/001-core-presenter-obs-remote/spec.md`

## 1. Summary

Aplikasi dibangun sebagai aplikasi desktop **Tauri v2** dengan inti backend **Rust** dan antarmuka web **Svelte 5 + TypeScript**. Di dalam proses Rust yang sama, berjalan server lokal **Axum** (HTTP + WebSocket di atas **Tokio**) yang menyiarkan state presentasi tunggal (`PresentationState`) secara waktu nyata ke jendela proyektor multi-monitor, **OBS Browser Source** (`/obs` *lower-third* transparan), **Stage Display** (`/stage` *read-only*), dan **Mobile Web Remote** (`/remote` terproteksi PIN sesi + QR code). Seluruh data lagu, ayat Alkitab Indonesia, jadwal, dan tema disimpan secara luring di **SQLite** dengan ekstensi **FTS5** untuk pencarian instan di bawah 100 ms.

## 2. Technical Context

- **Language / Runtime:** Rust (Edition 2021, 1.82+) untuk backend core; TypeScript 5 untuk UI desktop & klien web.
- **Primary Frameworks & Libraries:**
  - Desktop Shell & Multi-Window: Tauri v2 (`tauri`, `tauri-plugin-global-shortcut`, `tauri-plugin-dialog`, `tauri-plugin-fs`)
  - Frontend UI (Desktop + OBS + Stage + Remote): Svelte 5 + Vite + Tailwind CSS (satu *build* SPA/multi-entry yang di-bundle ke binary Tauri dan disajikan juga oleh Axum)
  - Embedded Local Server: `axum` (HTTP + WebSocket), `tokio`, `tower-http` (static asset serving + CORS lokal)
  - Utilitas Jaringan & QR: `local-ip-address`, `qrcode` (SVG/Data URL untuk jendela desktop)
  - Serialisasi: `serde`, `serde_json`
- **Storage / Persistence:** SQLite 3 lokal via `sqlx` (mode `WAL`, *migrations* tertanam di binary) dengan tabel virtual **FTS5** untuk pencarian lagu dan Alkitab; aset media (gambar/video latar belakang, logo) disimpan di direktori data lokal aplikasi.
- **Testing Stack:** `cargo test` (unit test state engine, aturan kunci Black/Logo, validasi PIN & rate limiter, FTS5 query di SQLite in-memory, serta integration test HTTP/WebSocket Axum); `vitest` untuk logika frontend & parser impor TXT/JSON.
- **Target Platform:** **Windows 10/11** (WebView2, bundle `.exe`/`.msi`) dan **Linux / Ubuntu** (WebKitGTK, bundle `.deb`/`.AppImage`). Pengembangan dilakukan secara lokal di Ubuntu, sementara build installer lintas platform Windows & Linux diotomasi melalui GitHub Actions (`tauri-action` pada `windows-latest` dan `ubuntu-22.04`). Untuk pengujian *global hotkeys* dan penempatan otomatis multi-monitor di Linux, sesi X11 (Xorg) disarankan.
- **Performance & Scale Goals:**
  - Propagasi perubahan slide WebSocket lokal `< 50 ms` (`NFR-001`).
  - Pencarian FTS5 `< 100 ms` untuk `>= 5.000` lagu dan `~31.000` ayat Alkitab (`NFR-002`).
  - Jejak memori rendah dan opsi penonaktifan pratinjau animasi video di jendela operator agar tidak mengganggu *encoding* OBS Studio di 1 PC (`FR-013`).
- **Constraints:**
  - 100% *offline-first* (`NFR-003`).
  - Server lokal hanya beroperasi di jaringan lokal/LAN (`0.0.0.0:<port>` pada subnet lokal tanpa port-forwarding eksternal); mutasi kontrol wajib PIN sesi (`NFR-004`).
  - Kontrol scene/audio OBS dua arah (`obws`) **ditunda ke Fase 2** sesuai klarifikasi MVP.

## 3. Constitution Check

Evaluasi desain terhadap `.specify/memory/constitution.md` (v1.0.0):

| Principle | Status | Notes / Verification |
| --- | --- | --- |
| Principle I: Single-PC Coexistence & Low Overhead | PASS | Tauri v2 memanfaatkan WebView2 bawaan Windows dan WebKitGTK bawaan Linux (tanpa Chromium terpisah seperti Electron). Mode hemat grafis (`FR-013`) menjeda elemen `<video>` di jendela operator saat *live* sehingga GPU tetap fokus untuk OBS. |
| Principle II: Single Source of Truth untuk Multi-Output | PASS | `PresentationEngine` di Rust memegang `Arc<RwLock<PresentationState>>` tunggal dan menyiarkan `ServerEvent` via `tokio::sync::broadcast` ke jendela proyektor, `/obs`, `/stage`, dan `/remote`. |
| Principle III: Zero-Install Local Remote & Offline-First | PASS | Axum menyajikan bundle halaman `/remote` dan `/stage` langsung dari aset lokal ke browser HP di Wi-Fi lokal (tanpa aplikasi mobile dan tanpa internet). Data tersimpan penuh di SQLite lokal. |
| Principle IV: Live-Safe Operator Ergonomics & Access Control | PASS | `tauri-plugin-global-shortcut` menangani hotkey global Windows meski fokus berada di OBS. Endpoint `/ws/remote` memverifikasi token sesi hasil validasi PIN 4 digit dengan *rate limit* percobaan gagal, dan mode Black/Logo terkunci sampai dimatikan manual. |
| Principle V: Dual-Layout Output Independence | PASS | `ServerEvent` hanya mengirim data konten slide dan metadata tampilan; jendela proyektor merender tata letak penuh berlatar media sementara `/obs` merender tata letak *lower-third* transparan (`background: transparent`) dengan gaya independen. |

## 4. Project Structure

```text
rust-worship-presenter/
├── .github/
│   └── workflows/
│       └── release.yml             # CI/CD GitHub Actions: build & release lintas platform (Windows & Linux)
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── migrations/
│   │   ├── 0001_init_songs_schedules_themes.sql
│   │   └── 0002_init_bible_fts5.sql
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       ├── state/
│       │   ├── mod.rs
│       │   ├── presentation.rs     # PresentationEngine, PresentationState, aturan kunci Black/Logo
│       │   └── remote_session.rs   # Generator PIN 4 digit, token sesi, rate limiter
│       ├── db/
│       │   ├── mod.rs
│       │   ├── songs_repo.rs       # CRUD lagu + pencarian FTS5
│       │   ├── bible_repo.rs       # Parser referensi (Yoh 3:16) + pencarian FTS5 TB
│       │   ├── schedules_repo.rs   # CRUD & reorder jadwal ibadah
│       │   └── themes_repo.rs      # Tema proyektor & lower-third OBS
│       ├── server/
│       │   ├── mod.rs              # Bootstrap server Axum di background Tokio task
│       │   ├── routes.rs           # Static SPA (/obs, /stage, /remote) & REST API
│       │   └── ws.rs               # Handler /ws/view (read-only) & /ws/remote (auth)
│       ├── importers/
│       │   ├── mod.rs
│       │   ├── songs_importer.rs   # Impor TXT & JSON lagu (FR-014)
│       │   └── bible_importer.rs   # Impor JSON/TXT Alkitab Indonesia (FR-014)
│       ├── commands/
│       │   ├── mod.rs              # Tauri IPC commands (operator, monitor, QR, import)
│       │   └── window_manager.rs   # Deteksi monitor & toggle fullscreen proyektor
│       └── hotkeys.rs              # Registrasi global hotkeys (Next, Prev, Clear)
├── src/                            # Frontend Svelte 5 + TypeScript
│   ├── main.ts
│   ├── App.svelte                  # Router ringan berdasarkan path/window label
│   ├── lib/
│   │   ├── types.ts                # Kontrak tipe data (sinkron dengan Rust serde)
│   │   ├── wsClient.ts             # Klien WebSocket dengan auto-reconnect eksponensial
│   │   └── ipc.ts                  # Wrapper Tauri invoke()
│   ├── views/
│   │   ├── operator/               # UI Operator: Bank Lagu, Alkitab, Jadwal, Live Preview, QR/PIN
│   │   ├── projector/              # Jendela Proyektor Fullscreen (media background + teks penuh)
│   │   ├── obs/                    # Halaman /obs (transparan, lower-third, auto-fit teks panjang)
│   │   ├── stage/                  # Halaman /stage (read-only: lirik aktif, next slide, jam)
│   │   └── remote/                 # Halaman /remote (login PIN, jadwal, Next/Prev, bagian lagu, Clear/Black/Logo)
│   └── components/                 # Komponen bersama (SlideRenderer, LowerThirdRenderer, ThemeEditor)
└── package.json
```

## 5. Architecture, Data Model & Contracts

### Key Components
- **`PresentationEngine` (`src-tauri/src/state/presentation.rs`):** Sumber kebenaran tunggal yang memproses seluruh mutasi slide dan status tampilan (`Live`, `ClearText`, `BlackScreen`, `Logo`). Menegakkan aturan **FR-005**: saat `display_mode` bernilai `BlackScreen` atau `Logo`, perintah `NextSlide`, `PrevSlide`, atau `SelectSlide` hanya memperbarui `active_item_id` dan `active_slide_index` tanpa mengubah `display_mode` sampai perintah `SetDisplayMode(Live)` diterima secara eksplisit; sedangkan saat `display_mode` bernilai `ClearText`, pemilihan slide baru otomatis mengembalikan `display_mode` ke `Live`.
- **`AxumLocalServer` (`src-tauri/src/server/`):** Berjalan di thread/task Tokio internal Tauri pada port lokal yang dapat dikonfigurasi (default `38450`). Menyajikan berkas frontend statis serta dua jalur WebSocket terpisah: `/ws/view` (khusus *read-only* untuk `/obs`, `/stage`, dan jendela proyektor) dan `/ws/remote` (wajib token sesi hasil validasi PIN untuk `/remote`).
- **`SqliteRepository` (`src-tauri/src/db/`):** Mengelola koneksi SQLite mode WAL, tabel relasional, serta tabel virtual FTS5 (`songs_fts` dan `bible_verses_fts`) dengan sinkronisasi atomik pada tingkat transaksi aplikasi di `songs_repo.rs` saat `save_song`/`delete_song` dipanggil (selaras dengan `data-model.md`).
- **`WindowManager` & `GlobalHotkeyManager`:** Mendeteksi daftar monitor Windows 10/11 dan Linux (X11) via API Tauri, menempatkan jendela `projector` tanpa bingkai (*borderless fullscreen*) di monitor sekunder, serta menangani pemulihan aman jika monitor proyektor tercabut (catatan: di Linux Wayland, pemosisian jendela otomatis dan pendaftaran global hotkey tunduk pada batasan protokol Wayland). `GlobalHotkeyManager` mendaftarkan pintasan global (default dapat diubah, misalnya `Ctrl+Alt+Right`, `Ctrl+Alt+Left`, `Ctrl+Alt+C`) agar tetap aktif ketika fokus OS sedang berada di OBS Studio.
- **`ImporterService` (`src-tauri/src/importers/`):** Parser deterministik untuk impor file `.txt` (berbasis penanda `[Verse 1]`, `[Chorus]`, dll.) dan `.json` terstruktur untuk bank lagu maupun teks Alkitab Indonesia; serta mengelola aset media lokal dengan menyalin berkas gambar/video latar belakang dan logo pilihan operator ke direktori `app_data_dir/media/` dengan validasi ekstensi (`png`, `jpg`, `webp`, `mp4`, `webm`), sanitasi nama berkas, dan batas ukuran berkas sebelum disajikan lewat `GET /media/:filename`.

### Data Model / State Changes
- Skema tabel SQLite lengkap, indeks FTS5, struktur tema proyektor vs. *lower-third* OBS, format impor TXT/JSON, serta struktur *in-memory* `PresentationState` dan `RemoteSession` didokumentasikan secara rinci di [`data-model.md`](./data-model.md).

### Interfaces & Contracts

#### 1. HTTP & WebSocket Endpoints (Axum Local Server)
- `GET /obs` — Halaman OBS Browser Source berlatar transparan (*lower-third*).
- `GET /stage` — Halaman Stage Display *read-only* (lirik aktif, pratinjau slide berikutnya, jam).
- `GET /remote` — Antarmuka kontrol jarak jauh mobile web.
- `GET /media/:filename` — Penyajian media latar belakang/logo lokal secara aman (validasi nama berkas, anti *path traversal*).
- `POST /api/remote/auth` — Menerima `{ "pin": "1234" }`, memverifikasi terhadap `RemoteSession` (batas 5 percobaan gagal per menit per IP), mengembalikan `{ "token": "<session_token>" }` atau `401`/`429`.
- `GET /ws/view` — WebSocket *read-only*; langsung mengirim `StateSnapshot` saat terhubung lalu menyiarkan `ServerEvent` berikutnya.
- `GET /ws/remote?token=<session_token>` — WebSocket dua arah terautentikasi untuk mengirim `RemoteCommand` dan menerima `ServerEvent`.

#### 2. WebSocket Message Contracts (JSON, `serde(tag = "type")`)
- **`ServerEvent` (Server → Klien):**
  - `StateSnapshot`: `{ state: PresentationState, active_schedule: ScheduleDetail, active_theme: Theme }`
  - `PresentationUpdated`: `{ state: PresentationState }`
  - `ScheduleUpdated`: `{ schedule: ScheduleDetail }`
  - `ThemeUpdated`: `{ theme: Theme }`
  - `Error`: `{ code: string, message: string }`
- **`RemoteCommand` (Klien `/remote` → Server):**
  - `NextSlide` / `PrevSlide`
  - `SelectScheduleItem`: `{ item_id: string, slide_index: number }`
  - `SelectSlideIndex`: `{ slide_index: number }`
  - `SetDisplayMode`: `{ mode: "Live" | "ClearText" | "BlackScreen" | "Logo" }`

#### 3. Tauri IPC Commands (Desktop Operator → Rust Core)
- Lagu & Alkitab: `list_songs`, `search_songs_fts`, `save_song`, `delete_song`, `search_bible`, `import_songs_file`, `import_bible_file`
- Jadwal & Tema: `list_schedules`, `save_schedule`, `load_schedule`, `list_themes`, `save_theme`, `import_media_asset`, `list_media_assets`
- Presentasi & Monitor: `dispatch_presentation_command`, `list_monitors`, `open_projector_window`, `close_projector_window`, `set_low_gpu_preview`
- Remote & Jaringan: `get_remote_connection_info` (mengembalikan URL lokal, SVG QR code, PIN 4 digit, dan jumlah klien terhubung), `regenerate_remote_pin`

## 6. Complexity Tracking

Tidak ada pelanggaran terhadap `.specify/memory/constitution.md` — seluruh 5 prinsip lulus (*PASS*) tanpa memerlukan pengecualian.

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --- | --- | --- |
| None | - | - |
