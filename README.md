# Rust Worship Presenter

Aplikasi desktop presentasi lirik, Alkitab luring, dan jadwal ibadah bergaya EasyWorship berbasis **Rust + Tauri v2 + Svelte 5 + Axum WebSocket**, dirancang khusus untuk **setup 1 komputer bersama OBS Studio**:

- **Dual-Layout Output Independen:** Proyektor layar penuh (multi-monitor, latar warna/gambar/video) tersinkronisasi `< 50 ms` dengan **OBS Browser Source (`/obs`)** berlatar transparan (*lower-third* otomatis menyesuaikan panjang teks).
- **Zero-Install Mobile Web Remote (`/remote`):** Scan QR Code + PIN 4 digit di jaringan Wi-Fi lokal (rate limit 5 percobaan/60 detik per IP, pencabutan sesi seketika saat PIN di-regenerate).
- **Stage Display (`/stage`):** Layar panggung *read-only* dengan lirik aktif, bocoran slide berikutnya (`NEXT:`), dan jam lokal.
- **100% Offline-First:** Bank lagu, Alkitab Indonesia (Terjemahan Baru / TB), jadwal ibadah, tema, dan media lokal disimpan di SQLite (`WAL` + indeks **FTS5** `< 100 ms`).
- **Live-Safe Controls:** Mode **Black Screen** dan **Logo** tetap terkunci saat berpindah slide sampai operator menonaktifkannya secara manual; mode **Clear Text** otomatis kembali ke **Live** saat slide baru dipilih; opsi **Low-GPU Preview** menjeda video pratinjau di jendela operator agar encoding OBS tetap mulus.

---

## Arsitektur Singkat

- **Desktop Core (`src-tauri/`):** Tauri v2 (multi-window `operator` & `projector` dengan least-privilege capabilities dan CSP eksplisit), `PresentationEngine` (Single Source of Truth), `RemoteSession` (CSPRNG PIN + rate limiter + revocation), SQLite FTS5 (`sqlx`), dan server lokal **Axum** pada port default `38450`.
- **Web UI (`src/`):** Svelte 5 + TypeScript + Tailwind CSS yang melayani 5 tampilan sekaligus: `/` (Operator), `/projector` (Proyektor), `/obs` (OBS Lower-Third Transparan), `/stage` (Stage Display), dan `/remote` (Mobile Remote).
- **Headless Server (`rwp_server`):** Binary Rust produksi untuk pengujian integrasi/E2E maupun penayangan server lokal tanpa GUI desktop.

---

## Alur Pengembangan dengan Docker (Direkomendasikan di Ubuntu)

Seluruh toolchain Rust (`rustc`, `cargo`, `rustfmt`, `clippy`), pustaka sistem Tauri v2 (WebKitGTK 4.1, GTK 3, libxdo, appindicator, librsvg, patchelf), Node.js 24, dan Playwright Chromium sudah dikemas di dalam `Dockerfile.dev` dan `docker-compose.dev.yml` (berbasis `ubuntu:24.04` dengan volume cache Cargo/target dan UID/GID `1000:1000`).

### 1. Build Image Development

```bash
docker compose -f docker-compose.dev.yml build
```

### 2. Verifikasi Toolchain di Dalam Container

```bash
docker compose -f docker-compose.dev.yml run --rm dev bash -lc \
  "rustc --version && cargo --version && cargo clippy --version && node --version && pkg-config --modversion webkit2gtk-4.1"
```

### 3. Menjalankan Test, Lint, & Build di Dalam Container

```bash
# Frontend: type-check, unit test (Vitest), dan build produksi
docker compose -f docker-compose.dev.yml run --rm dev bash -lc \
  "npm ci && npx tsc --noEmit && npm test && npm run build"

# Backend Rust: format check, clippy strict, dan seluruh unit/integration/benchmark tests
docker compose -f docker-compose.dev.yml run --rm dev bash -lc \
  "cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test"

# Build bundle desktop Linux (.deb & .AppImage)
docker compose -f docker-compose.dev.yml run --rm dev bash -lc \
  "npm run build && npm run tauri build -- --bundles deb,appimage"
```

### 4. Menjalankan Server Lokal Headless (`rwp_server`) untuk Preview Web / E2E

```bash
docker compose -f docker-compose.dev.yml run --rm --service-ports dev bash -lc \
  "npm run build && cargo run --manifest-path src-tauri/Cargo.toml --bin rwp_server -- \
    --db /tmp/worship-demo.db \
    --media-dir /tmp/worship-media \
    --static-dir /workspace/dist \
    --port 38450 \
    --import-songs /workspace/samples/songs_sample.txt \
    --import-songs /workspace/samples/songs_sample.json \
    --import-bible /workspace/samples/bible_tb_sample.json \
    --build-schedule-from-db"
```

Output stdout akan mencetak baris JSON berisi PIN aktif (misalnya `{"ready":true,"port":38450,"pin":"1234"}`), dan semua halaman dapat langsung dibuka dari browser host di `http://localhost:38450/remote`, `/projector`, `/obs`, dan `/stage`.

---

## Setup Native (Windows 10/11 & Ubuntu)

### Windows 10/11
1. Pasang **Rust Toolchain** (`rustup`, Rust 1.82+) dan **Visual Studio C++ Build Tools** (workload *Desktop development with C++*).
2. Pasang **Node.js 24+** (`npm`).
3. **WebView2 Runtime** sudah tersedia secara bawaan pada Windows 10/11.
4. Jalankan mode pengembangan atau build installer (`.exe` NSIS & `.msi`):
   ```powershell
   npm ci
   npm run tauri dev
   # atau build installer rilis:
   npm run tauri build -- --bundles nsis,msi
   ```

### Linux (Ubuntu 22.04 / 24.04)
1. Pasang dependensi sistem Tauri v2:
   ```bash
   sudo apt update
   sudo apt install -y \
     build-essential curl wget file pkg-config \
     libssl-dev libsqlite3-dev \
     libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev \
     libayatana-appindicator3-dev librsvg2-dev patchelf
   ```
2. Pastikan **Rust Toolchain** (`rustup` + `rustfmt` + `clippy`) dan **Node.js 24+** terpasang.
3. Jalankan aplikasi atau build paket `.deb` & `.AppImage`:
   ```bash
   npm ci
   npm run tauri dev
   # atau build installer Linux:
   npm run tauri build -- --bundles deb,appimage
   ```

> **Catatan Ubuntu X11 vs. Wayland:**
> - **Ubuntu on Xorg (X11)** sangat disarankan untuk operasional penuh: mendukung registrasi *global hotkeys* (`Ctrl+Alt+Right`, `Ctrl+Alt+Left`, `Ctrl+Alt+C`) saat jendela aktif berada di OBS Studio serta penempatan otomatis jendela proyektor *borderless fullscreen* pada monitor sekunder.
> - **Ubuntu Wayland:** Pembatasan protokol keamanan Wayland menghalangi aplikasi menangkap pintasan global secara bebas dan memposisikan jendela secara absolut ke monitor tertentu. Aplikasi tetap berjalan aman tanpa crash (menampilkan peringatan sesi pada panel Pengaturan), dan Anda dapat memindahkan jendela proyektor ke monitor kedua secara manual atau mengontrol slide lewat Mobile Remote (`/remote`).

---

## Konfigurasi OBS Studio (Browser Source Transparan)

1. Jalankan **Rust Worship Presenter** pada PC yang sama dengan OBS Studio.
2. Pada aplikasi Operator, klik tombol **Salin URL `/obs`** (default: `http://localhost:38450/obs`).
3. Di OBS Studio, tambahkan sumber baru: **Sources -> `+` -> Browser**.
4. Masukkan pengaturan berikut:
   - **URL:** `http://localhost:38450/obs`
   - **Width:** `1920` | **Height:** `1080` (sesuaikan dengan *Base Canvas Resolution* OBS)
   - **FPS:** `30` (hemat CPU/GPU)
   - **Custom CSS:** biarkan kosong atau `body { background-color: rgba(0, 0, 0, 0); margin: 0 auto; overflow: hidden; }`
   - Centang **Refresh browser when scene becomes active** (opsional; halaman `/obs` sudah memiliki *auto-reconnect* WebSocket otomatis).
5. Aktifkan opsi **Low-GPU Preview** di jendela Operator jika memakai latar belakang video animasi di proyektor agar GPU tetap difokuskan untuk encoding OBS.

---

## Endpoint Lokal & Aturan Firewall LAN (Port `38450`)

Server lokal berjalan pada port `38450` (hanya untuk jaringan lokal/LAN):

| Endpoint | Fungsi | Akses |
| --- | --- | --- |
| `http://localhost:38450/obs` | Overlay *lower-third* transparan untuk OBS Studio | Read-Only (`/ws/view`) |
| `http://<IP-LAN-PC>:38450/stage` | Stage Display (lirik aktif, `NEXT:`, jam) | Read-Only (`/ws/view`) |
| `http://<IP-LAN-PC>:38450/remote` | Mobile Web Remote untuk browser HP | Wajib PIN 4 Digit (`/api/remote/auth` + `/ws/remote`) |
| `http://localhost:38450/projector` | Tampilan proyektor web (cadangan / preview) | Read-Only (`/ws/view`) |

### Aturan Firewall yang Disarankan (Khusus Subnet LAN)

- **Ubuntu (`ufw`):** Batasi akses port `38450` hanya ke jaringan lokal privat (jangan buka ke internet publik):
  ```bash
  sudo ufw allow from 192.168.0.0/16 to any port 38450 proto tcp
  # Jika jaringan gereja memakai subnet 10.x atau 172.16.x:
  # sudo ufw allow from 10.0.0.0/8 to any port 38450 proto tcp
  # sudo ufw allow from 172.16.0.0/12 to any port 38450 proto tcp
  ```
- **Windows 10/11 (Windows Defender Firewall):**
  Saat pertama kali membuka aplikasi, centang **Private networks** saja (jangan centang *Public networks*) lalu pilih **Allow access**.

---

## Berkas Contoh & Format Impor Luring (`samples/`)

Repositori ini menyertakan berkas sampel ibadah bahasa Indonesia siap pakai di direktori `samples/`:

- `samples/songs_sample.txt`: 5 lagu pujian/penyembahan multi-bagian dalam format teks biasa (`.txt`).
- `samples/songs_sample.json`: 5 lagu dalam format JSON array terstruktur.
- `samples/bible_tb_sample.json`: Sampel ayat Alkitab Terjemahan Baru (TB) lengkap dengan alias kitab (`Kej`, `Mzm`, `Yoh`, `1 Kor`, `Rm`, `Flp`, dll.).

### Format Impor Lagu Teks Biasa (`.txt`)
Pisahkan antar lagu menggunakan baris `---`, tandai bagian dengan `[Verse 1]`, `[Pre-Chorus]`, `[Chorus]`, `[Bridge]`, atau `[Ending]`, dan pisahkan antar slide dalam satu bagian dengan satu baris kosong:

```text
Besar Setia-Mu

[Verse 1]
Besar setia-Mu, ya Tuhan Bapaku
Tiada bayang perubahan pada-Mu

Kasih-Mu kekal selamanya teguh
Seperti dahulu tetap selamanya

[Chorus]
Besar setia-Mu, besar setia-Mu
Setiap pagi kulihat rahmat-Mu
```

### Format Impor Lagu JSON (`.json`)
```json
[
  {
    "title": "Besar Setia-Mu",
    "author": "Thomas Chisholm",
    "sections": [
      {
        "type": "verse",
        "label": "Verse 1",
        "slides": ["Besar setia-Mu, ya Tuhan Bapaku\nTiada bayang perubahan pada-Mu"]
      },
      {
        "type": "chorus",
        "label": "Chorus",
        "slides": ["Besar setia-Mu, besar setia-Mu\nSetiap pagi kulihat rahmat-Mu"]
      }
    ]
  }
]
```

### Format Impor Alkitab JSON (`.json`)
```json
{
  "translation": "TB",
  "verses": [
    {
      "bookNumber": 43,
      "bookName": "Yohanes",
      "bookAliases": "Yoh,Joh,Jn",
      "chapter": 3,
      "verse": 16,
      "text": "Karena begitu besar kasih Allah akan dunia ini..."
    }
  ]
}
```

---

## CI/CD Lintas Platform (GitHub Actions)

Strategi branch yang digunakan:
- **`main`:** Branch utama untuk *development* dan integrasi fitur.
- **`production`:** Branch khusus rilis produksi. Merge atau push ke `production` akan memicu build installer dan publikasi GitHub Release otomatis.

Workflow yang aktif:
1. **CI (`.github/workflows/ci.yml`):** Berjalan pada setiap `push` dan `pull_request` ke `main` maupun `production`, mencakup:
   - `Frontend & Rust Checks`: `npm ci`, `npx tsc --noEmit`, `npm test`, `npm run build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, dan `cargo test`.
   - `Playwright E2E Suite`: build release `rwp_server` dan menjalankan suite Playwright E2E di Ubuntu 24.04.
2. **Build & Release (`.github/workflows/release.yml`):** Berjalan pada `push` ke `production`, push tag `v*`, atau `workflow_dispatch` untuk menjalankan `ci-gate`, membangun installer Windows (`.exe`/`.msi`) dan Linux (`.deb`/`.AppImage`), lalu mempublikasikan GitHub Release.
