# Tasks: Core Worship Presenter, OBS Overlay & Mobile Remote (MVP)

**Feature ID:** 001-core-presenter-obs-remote
**Inputs:** `spec.md`, `plan.md`, `data-model.md`
**Conventions:**
- `[P]` = Dapat dijalankan secara paralel (berkas berbeda, tidak ada dependensi yang belum selesai)
- `[US1]`–`[US5]` = Memetakan tugas ke *User Story* spesifik pada `spec.md`
- Setiap tugas mencantumkan *target file path* konkret

## Phase 1: Setup (Shared Infrastructure)

- [x] T001 Inisialisasi proyek Tauri v2 + Svelte 5 + Vite + Tailwind CSS beserta seluruh dependensi Rust (`axum`, `tokio`, `tower-http`, `sqlx`, `serde`, `qrcode`, `local-ip-address`, `tauri-plugin-global-shortcut`, `tauri-plugin-dialog`, `tauri-plugin-fs`) pada `package.json` dan `src-tauri/Cargo.toml`
- [x] T002 [P] Konfigurasi *linting*, *formatting*, dan *test runner* (`rustfmt`, `clippy`, `cargo test`, `vitest`) pada `src-tauri/Cargo.toml` dan `vite.config.ts`
- [x] T003 [P] Konfigurasi multi-window (jendela `operator` & `projector`) serta kapabilitas izin Windows 10/11 & Linux pada `src-tauri/tauri.conf.json` dan `src-tauri/capabilities/default.json`

## Phase 2: Foundational (Blocking Prerequisites)

Selesaikan seluruh fase ini sebelum memulai implementasi *User Story*.

- [x] T004 Implementasi inisialisasi SQLite (mode WAL, `foreign_keys = ON`) dan migrasi skema `songs`, `song_sections`, `songs_fts`, `schedules`, `schedule_items`, `themes`, `bible_verses`, `bible_verses_fts` pada `src-tauri/migrations/0001_init_songs_schedules_themes.sql`, `src-tauri/migrations/0002_init_bible_fts5.sql`, dan `src-tauri/src/db/mod.rs`
- [x] T005 Implementasi `PresentationEngine` (`Arc<RwLock<PresentationState>>` + `tokio::sync::broadcast`) termasuk aturan kunci **Black Screen / Logo** (tetap terkunci saat pindah slide) dan aturan **ClearText** (otomatis kembali ke `Live` saat slide baru dipilih) (`FR-005`) beserta *unit tests* pada `src-tauri/src/state/presentation.rs`
- [x] T006 [P] Implementasi `RemoteSession` (generator PIN 4 digit, manajemen token sesi, dan *rate limiter* 5 percobaan/menit per IP) beserta *unit tests* pada `src-tauri/src/state/remote_session.rs` (`NFR-004`)
- [x] T007 Implementasi server lokal Axum (`AxumLocalServer`) di background Tokio task dengan routing statis SPA (`/obs`, `/stage`, `/remote`), `/media/:filename` anti *path traversal*, `POST /api/remote/auth`, `/ws/view` (*read-only*), dan `/ws/remote` (terautentikasi) pada `src-tauri/src/server/mod.rs`, `src-tauri/src/server/routes.rs`, dan `src-tauri/src/server/ws.rs`
- [x] T008 [P] Definisikan kontrak TypeScript yang sinkron dengan `serde` Rust, wrapper Tauri `invoke()`, dan klien WebSocket dengan *auto-reconnect* eksponensial pada `src/lib/types.ts`, `src/lib/ipc.ts`, dan `src/lib/wsClient.ts` (`NFR-005`)
- [x] T009 Implementasi router ringan frontend berbasis label jendela Tauri dan URL path (`/`, `/projector`, `/obs`, `/stage`, `/remote`) pada `src/App.svelte` dan `src/main.ts`

## Phase 3: User Story 1 - Manajemen Lagu, Jadwal Ibadah, & Proyeksi Layar Penuh (Priority: P1)

**Goal:** Operator dapat mengelola & mencari lagu secara instan, mengimpor lagu TXT/JSON, menyusun jadwal ibadah, dan menampilkan lirik layar penuh ke monitor proyektor lengkap dengan kontrol Clear/Black/Logo.
**Independent Test:** Buat atau impor lagu multi-bagian, masukkan ke jadwal, buka jendela proyektor di monitor kedua, cari lagu berdasarkan potongan lirik, pindah slide, dan uji tombol Clear Text, Black Screen, serta Logo (termasuk memastikan slide baru tidak membuka kunci Black/Logo).

- [x] T010 [P] [US1] Tulis *unit & integration tests* untuk CRUD lagu, pencarian FTS5 (`< 100 ms`), jadwal, tema, dan impor lagu TXT/JSON pada `src-tauri/tests/songs_schedules_test.rs`
- [x] T011 [P] [US1] Implementasi `songs_repo.rs` (CRUD lagu + bagian lagu + sinkronisasi atomik `songs_fts`) pada `src-tauri/src/db/songs_repo.rs` (`FR-001`, `FR-002`, `NFR-002`)
- [x] T012 [P] [US1] Implementasi `schedules_repo.rs` (CRUD & urut ulang item jadwal) dan `themes_repo.rs` (tema proyektor & *lower-third* OBS) pada `src-tauri/src/db/schedules_repo.rs` dan `src-tauri/src/db/themes_repo.rs` (`FR-003`, `FR-006`)
- [x] T013 [P] [US1] Implementasi parser impor lagu format teks biasa (`.txt`) dan JSON sederhana (`.json`) pada `src-tauri/src/importers/songs_importer.rs` dan `src-tauri/src/importers/mod.rs` (`FR-014`)
- [x] T014 [US1] Implementasi `window_manager.rs` untuk deteksi monitor Windows 10/11 & Linux X11, pembukaan/penutupan jendela `projector` *borderless fullscreen*, dan pemulihan aman saat monitor terputus pada `src-tauri/src/commands/window_manager.rs` (`FR-004`)
- [x] T015 [US1] Hubungkan seluruh Tauri IPC commands (`list_songs`, `search_songs_fts`, `save_song`, `delete_song`, `import_songs_file`, `list_schedules`, `save_schedule`, `load_schedule`, `list_themes`, `save_theme`, `dispatch_presentation_command`, `list_monitors`, `open_projector_window`, `close_projector_window`, `import_media_asset` [validasi ekstensi `png`/`jpg`/`webp`/`mp4`/`webm`, sanitasi nama berkas, penyalinan ke `app_data_dir/media/`], `list_media_assets`) pada `src-tauri/src/commands/mod.rs` dan `src-tauri/src/lib.rs`
- [x] T016 [P] [US1] Bangun komponen `SlideRenderer.svelte` (dukungan gambar, video *looping*, warna solid, tipografi, bayangan) dan `ThemeEditor.svelte` (termasuk dukungan pemilihan & unggah berkas media latar belakang/logo lokal via `import_media_asset` dan `list_media_assets`) pada `src/components/SlideRenderer.svelte` dan `src/components/ThemeEditor.svelte` (`FR-006`)
- [x] T017 [US1] Bangun antarmuka desktop Operator sesuai `DESIGN.md` v1.1.0 (Bank Lagu + *live search*, editor lagu multi-bagian, modal impor TXT/JSON, panel Jadwal *drag-and-drop* dengan form/modal tambah & edit teks pengumuman [`announcement`], *Live Preview*, pemilih monitor, dan tombol Clear/Black/Logo dengan indikator kunci aktif) pada `src/views/operator/OperatorView.svelte` (`FR-001`–`FR-006`, `FR-014`)
- [x] T018 [US1] Bangun jendela Proyektor layar penuh yang berlangganan `/ws/view` untuk merender slide aktif dan mode Clear/Black/Logo pada `src/views/projector/ProjectorView.svelte` (`FR-004`, `FR-005`, `FR-006`)

## Phase 4: User Story 2 - Overlay Lirik Transparan untuk OBS Studio (Priority: P1)

- [x] T019 [P] [US2] Tulis *integration tests* untuk endpoint `GET /obs`, propagasi `/ws/view` (*read-only*, `< 50 ms`), dan penyembunyian teks saat Clear/Black/Logo pada `src-tauri/tests/obs_overlay_test.rs` (`FR-007`, `NFR-001`)
- [x] T020 [P] [US2] Bangun komponen `LowerThirdRenderer.svelte` dengan latar transparan, pengaturan `maxLines`, dan penyesuaian otomatis (*auto-fit* / pemecahan baris) untuk lirik panjang pada `src/components/LowerThirdRenderer.svelte` (`FR-006`, `FR-007`)
- [x] T021 [US2] Bangun halaman `/obs` yang terhubung ke `/ws/view` dengan *auto-reconnect* dan menyembunyikan teks hingga transparan penuh pada mode `ClearText`, `BlackScreen`, atau `Logo` di `src/views/obs/ObsOverlay.svelte` (`FR-005`, `FR-007`, `NFR-005`)
- [x] T022 [US2] Tambahkan panel pengaturan tema *lower-third* OBS independen dan tombol salin URL OBS Browser Source di antarmuka Operator pada `src/views/operator/ObsSettingsPanel.svelte` (`FR-006`, `FR-007`)

## Phase 5: User Story 3 - Kontrol Jarak Jauh via Browser HP (1-Scan + PIN) (Priority: P1)

- [x] T023 [P] [US3] Tulis *integration tests* untuk `POST /api/remote/auth`, penolakan PIN salah, batas 5 percobaan (`429`), penolakan `/ws/remote` tanpa token, dan eksekusi `RemoteCommand` pada `src-tauri/tests/remote_auth_test.rs` (`FR-008`, `FR-009`, `NFR-004`)
- [x] T024 [P] [US3] Implementasi IPC commands `get_remote_connection_info` (deteksi IP LAN lokal via `local-ip-address`, pembuatan SVG QR code via `qrcode`, PIN aktif) dan `regenerate_remote_pin` pada `src-tauri/src/commands/mod.rs` (`FR-009`)
- [x] T025 [US3] Bangun halaman Mobile Web Remote (`/remote`) sesuai `DESIGN.md` v1.1.0 dengan layar login PIN, bar atas `Logo | Black | Clear`, *Live Preview* 16:9 ringan, bar navigasi `Prev | Slide X of Y | Next`, lompat bagian lagu (*Verse*/*Chorus*/*Bridge*), daftar slide bertumbnail mini, serta banner status koneksi & *auto-reconnect* pada `src/views/remote/MobileRemote.svelte` (`FR-008`, `FR-009`, `NFR-005`)
- [x] T026 [US3] Tambahkan modal QR Code + PIN sesi serta tombol *Regenerate PIN* pada bilah atas antarmuka Operator di `src/views/operator/RemoteQrModal.svelte` (`FR-009`)

## Phase 6: User Story 4 - Pencarian & Proyeksi Ayat Alkitab Luring (Priority: P2)

- [x] T027 [P] [US4] Tulis *unit tests* untuk parser referensi Alkitab Indonesia (`Yoh 3:16`, `Yohanes 3:16-18`), pencarian kata kunci FTS5 (`< 100 ms`), dan impor JSON/TXT Alkitab pada `src-tauri/tests/bible_search_test.rs` (`FR-011`, `FR-014`, `NFR-002`)
- [x] T028 [P] [US4] Implementasi `bible_repo.rs` (parser referensi kitab/pasal/ayat + query terjemahan tunggal TB + `bible_verses_fts`) dan `bible_importer.rs` pada `src-tauri/src/db/bible_repo.rs` dan `src-tauri/src/importers/bible_importer.rs` (`FR-011`, `FR-014`)
- [x] T029 [US4] Hubungkan IPC commands `search_bible` dan `import_bible_file` serta dukungan proyeksi satu/rentang ayat ke `PresentationEngine` pada `src-tauri/src/commands/mod.rs` (`FR-011`)
- [x] T030 [US4] Bangun tab pencarian & proyeksi Alkitab pada `src/views/operator/BiblePanel.svelte` serta tampilan label referensi ayat pada `src/components/SlideRenderer.svelte` dan `src/components/LowerThirdRenderer.svelte` (`FR-011`)

## Phase 7: User Story 5 - Stage Display & Ergonomi Operasional Satu Komputer (Priority: P2)

- [x] T031 [P] [US5] Bangun halaman Stage Display *read-only* (`/stage`) yang terhubung ke `/ws/view` untuk menampilkan lirik aktif, pratinjau slide berikutnya, jam saat ini, dan status koneksi pada `src/views/stage/StageDisplay.svelte` (`FR-010`, `NFR-004`, `NFR-005`)
- [x] T032 [P] [US5] Implementasi registrasi global hotkeys Windows 10/11 & Linux X11 (`NextSlide`, `PrevSlide`, `ClearText`) via `tauri-plugin-global-shortcut` pada `src-tauri/src/hotkeys.rs` dan sambungkan ke `src-tauri/src/lib.rs` (`FR-012`)
- [x] T033 [US5] Implementasi opsi mode hemat grafis (`set_low_gpu_preview`) yang menjeda pratinjau `<video>` animasi pada jendela Operator tanpa menghentikan video di Proyektor pada `src/views/operator/LivePreview.svelte` (`FR-013`)
- [x] T034 [US5] Tambahkan tombol salin URL `/stage` serta pengaturan global hotkeys dan mode hemat grafis di modal preferensi Operator pada `src/views/operator/SettingsModal.svelte` (`FR-010`, `FR-012`, `FR-013`)

## Final Phase: Polish & Cross-Cutting Concerns

- [x] T035 [P] Siapkan contoh berkas impor lagu (`.txt`/`.json`) dan sampel Alkitab (`.json`) luring beserta panduan konfigurasi Windows 10/11, Ubuntu, & OBS Browser Source pada `samples/` dan `README.md` (`NFR-003`, `FR-014`)
- [x] T036 Jalankan seluruh *test suite* (`cargo test` dan `vitest`) serta verifikasi benchmark pencarian FTS5 (`< 100 ms`), propagasi WebSocket lokal (`< 50 ms`), dan proteksi PIN (`NFR-001`, `NFR-002`, `SC-003`, `SC-004`)
- [x] T037 Lakukan uji coba operasional satu komputer bersama OBS Studio (persiapan jadwal 5 lagu `< 5 menit` dan simulasi stabilitas 60 menit tanpa *frame drop* atau *crash*) (`SC-001`, `SC-002`)
