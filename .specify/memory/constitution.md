# Project Constitution: Rust Worship Presenter

**Version:** 1.0.0
**Last Updated:** 2026-12-20
**Status:** Active

## 1. Project Vision

Membangun aplikasi desktop presentasi lirik dan ibadah bergaya EasyWorship berbasis Rust yang ringan untuk dijalankan berdampingan dengan OBS Studio di satu komputer, dengan dukungan overlay transparan di OBS dan kontrol jarak jauh melalui browser HP di jaringan lokal.

## 2. Core Principles

### Principle I: Single-PC Coexistence & Low Overhead
- **Rule:** Aplikasi MUST menjaga penggunaan CPU, GPU, dan RAM tetap rendah (berbasis inti Rust/Tauri dengan opsi penonaktifan pratinjau animasi saat streaming) dan MUST NOT mengganggu proses *encoding* video OBS Studio pada komputer yang sama.
- **Rationale:** Pada skenario satu komputer, aplikasi presentasi dan OBS berbagi sumber daya perangkat keras yang sama; efisiensi resource mencegah *frame drop* atau lag selama siaran langsung.

### Principle II: Single Source of Truth untuk Multi-Output
- **Rule:** Seluruh state presentasi aktif (slide aktif, konten lirik/ayat, mode Clear/Black/Logo, dan daftar jadwal) MUST dikelola secara terpusat di backend Rust dan disiarkan secara waktu nyata melalui WebSocket lokal ke seluruh klien output.
- **Rationale:** Menjamin layar proyektor, overlay OBS (`/obs`), Stage Display (`/stage`), dan kontrol HP (`/remote`) selalu sinkron dalam hitungan milidetik tanpa ketidaksinkronan data.

### Principle III: Zero-Install Local Remote & Offline-First
- **Rule:** Kontrol jarak jauh dari HP MUST berjalan langsung melalui browser web (PWA/mobile web) di jaringan Wi-Fi lokal tanpa aplikasi mobile terpisah, dan seluruh bank lagu, Alkitab, serta jadwal ibadah MUST tersimpan secara lokal (offline-first).
- **Rationale:** Memudahkan operator berganti perangkat dengan cepat (cukup scan QR code) dan memastikan ibadah tetap berjalan lancar meski koneksi internet terputus.

### Principle IV: Live-Safe Operator Ergonomics & Access Control
- **Rule:** Aksi kritis saat ibadah (pindah slide, Clear Text, Black Screen, Logo, dan pencarian cepat) MUST responsif, mendukung pintasan keyboard global saat fokus berada di OBS, dan kontrol remote HP MUST dilindungi mekanisme otorisasi lokal (seperti PIN sesi).
- **Rationale:** Mencegah kesalahan operasional saat acara berlangsung dan melindungi layar proyektor/OBS dari akses tidak sah oleh perangkat lain di jaringan Wi-Fi yang sama.

### Principle V: Dual-Layout Output Independence
- **Rule:** Data konten slide MUST dipisahkan dari tata letak tampilan sehingga satu aksi pemilihan slide secara bersamaan dapat merender tampilan layar penuh berlatar belakang di proyektor dan format *lower-third* berlatar transparan di OBS Browser Source.
- **Rationale:** Kebutuhan visual jemaat di ruangan (teks besar penuh) berbeda dengan kebutuhan penonton *live streaming* di OBS (teks ringkas di bagian bawah layar agar tidak menutupi kamera).

## 3. Engineering & Quality Standards

- **Testing:** Logika inti Rust (manajemen state presentasi, sinkronisasi WebSocket, pencarian FTS5 lagu/Alkitab, dan validasi PIN remote) MUST memiliki *unit tests*, disertai *integration tests* untuk endpoint HTTP dan WebSocket server lokal.
- **Security & Privacy:** Server lokal hanya beroperasi pada jaringan lokal (LAN/localhost) tanpa eksposur internet otomatis. Endpoint mutasi kontrol (`/remote` dan perintah WebSocket) MUST memverifikasi PIN sesi, sedangkan endpoint tampilan (`/obs`, `/stage`) MUST bersifat *read-only*.
- **Performance & Reliability:** Propagasi perubahan slide melalui WebSocket lokal MUST mencapai target latensi di bawah 50 ms; pencarian lirik/ayat berbasis SQLite FTS5 MUST merespons di bawah 100 ms; seluruh klien web (HP dan OBS) MUST memiliki mekanisme *auto-reconnect* otomatis jika koneksi jaringan sempat terputus.
- **Maintainability:** Struktur kode MUST modular antara Rust core (state manager, repositori SQLite, server Axum, integrasi opsional `obws`) dan modul antarmuka web (Operator, Proyektor, `/obs`, `/stage`, `/remote`) dengan kontrak pesan WebSocket yang terstruktur dan *type-safe*.

## 4. Governance & Amendment Rules

- Seluruh spesifikasi fitur (`spec.md`), rencana teknis (`plan.md`), dan daftar tugas (`tasks.md`) MUST lulus *Constitution Check* terhadap dokumen ini.
- Setiap pengecualian terhadap *Core Principle* MUST didokumentasikan dan dijelaskan alasannya secara eksplisit pada bagian *Complexity Tracking* di dalam `plan.md`.
- Perubahan konstitusi wajib menaikkan nomor versi (`MAJOR` untuk perubahan prinsip yang bersifat *breaking*, `MINOR` untuk penambahan prinsip baru, `PATCH` untuk klarifikasi redaksional) serta mencatat ringkasannya di *Sync Impact Report*.

## Sync Impact Report

- **v1.0.0 (2026-12-20):** Konstitusi awal proyek ditetapkan berdasarkan rancangan arsitektur Rust Worship Presenter (Tauri v2 + Axum WebSocket, SQLite FTS5, OBS Browser Source, dan Remote HP pada setup 1 komputer).
