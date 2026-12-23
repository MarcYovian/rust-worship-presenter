# Design System: Rust Worship Presenter

**Version:** 1.1.0
**Last Updated:** 2026-12-20
**Status:** Active
**Applies To:** Seluruh permukaan UI (`Operator`, `Projector`, `/obs`, `/stage`, `/remote`)

## 1. Filosofi Desain

Antarmuka **Rust Worship Presenter** dirancang dengan prinsip **Broadcast-Grade Low-Glare UI** agar aman, cepat, dan nyaman dipakai di ruang ibadah yang redup maupun saat *live streaming* di satu komputer:

1. **Rendah Silau (Dark-First):** Seluruh antarmuka kontrol (`Operator`, `Stage`, `Remote`) menggunakan tema gelap agar cahaya monitor atau layar HP tidak mengganggu jemaat di ruangan redup.
2. **Status *Live* Tanpa Ambiguitas:** Status keluaran (**Live**, **Clear Text**, **Black Screen**, **Logo**) dibedakan dengan warna semantik yang tegas dan konsisten di desktop maupun HP sehingga operator langsung tahu apa yang sedang tampil di proyektor dan OBS.
3. **Ramah GPU untuk Setup 1 Komputer:** Animasi UI dan transisi slide hanya memanfaatkan properti *compositor-friendly* (`opacity`, `transform`), tanpa *backdrop-filter blur* berlebihan pada elemen yang sering berubah agar GPU tetap diprioritaskan untuk *encoding* OBS Studio.
4. **Pemisahan Konten & Gaya (Dual-Layout):** Gaya tampilan Proyektor (layar penuh untuk jemaat) dan OBS Overlay (*lower-third* transparan untuk penonton siaran) dikelola secara independen sesuai `constitution.md` Prinsip V.

## 2. Palet Warna & Token Semantik

### 2.1 Surface & Text (Control UI: Operator & Mobile Remote)

| Token | Hex | Penggunaan |
| :--- | :--- | :--- |
| `--bg-base` | `#0B0E14` | Latar belakang utama aplikasi desktop dan latar OLED-friendly Mobile Remote |
| `--bg-surface` | `#121722` | Panel utama (Bank Lagu, Panel Jadwal, Panel Preview) |
| `--bg-elevated` | `#1A2130` | Kartu slide, modal, dropdown, input pencarian |
| `--bg-hover` | `#242E42` | Status hover item daftar dan tombol sekunder |
| `--border-subtle` | `#263043` | Garis pemisah antar panel dan kartu |
| `--border-strong` | `#3B4963` | Border input aktif dan kartu terpilih |
| `--text-primary` | `#F8FAFC` | Teks utama, judul lagu, isi lirik di kartu |
| `--text-secondary` | `#94A3B8` | Metadata (penulis, referensi ayat, label bagian) |
| `--text-muted` | `#64748B` | Placeholder input, pintasan keyboard, teks non-aktif |

### 2.2 Status Broadcast & Aksi Darurat

| Status / Aksi | Token | Hex | Makna Operasional |
| :--- | :--- | :--- | :--- |
| **Live (Aktif)** | `--state-live` | `#10B981` | Slide aktif sedang tampil normal di Proyektor & OBS |
| **Preview / Fokus** | `--state-accent` | `#3B82F6` | Item atau slide yang sedang dipilih di panel kontrol |
| **Clear Text** | `--state-clear` | `#F59E0B` | Teks disembunyikan (otomatis kembali ke Live saat klik slide baru) |
| **Black Screen (Terkunci)** | `--state-black` | `#EF4444` | Layar hitam terkunci hingga dimatikan manual oleh operator |
| **Logo (Terkunci)** | `--state-logo` | `#8B5CF6` | Layar logo terkunci hingga dimatikan manual oleh operator |
| **Koneksi Terputus** | `--state-offline` | `#DC2626` | Indikator WebSocket putus & sedang *auto-reconnect* |

### 2.3 Warna Label Bagian Lagu (Section Chips)

Digunakan pada kartu slide di Desktop Operator dan tombol lompat cepat di Mobile Remote agar struktur lagu terbaca dalam sekali lihat:

| Bagian Lagu | Warna Aksen | Latar Badge (15% alpha) |
| :--- | :--- | :--- |
| **Verse** | `#60A5FA` (Blue) | `rgba(96, 165, 250, 0.15)` |
| **Pre-Chorus** | `#22D3EE` (Cyan) | `rgba(34, 211, 238, 0.15)` |
| **Chorus** | `#34D399` (Emerald) | `rgba(52, 211, 153, 0.15)` |
| **Bridge** | `#C084FC` (Purple) | `rgba(192, 132, 252, 0.15)` |
| **Ending / Outro** | `#FB7185` (Rose) | `rgba(251, 113, 133, 0.15)` |
| **Alkitab / Pengumuman** | `#FBBF24` (Amber) | `rgba(251, 191, 36, 0.15)` |

## 3. Sistem Tipografi

| Peran | Font Stack | Ukuran & Bobot | Catatan |
| :--- | :--- | :--- | :--- |
| **UI Kontrol (Desktop & HP)** | `'Inter', 'Segoe UI', system-ui, sans-serif` | `13px–15px` (400/500/600) | Gunakan `font-variant-numeric: tabular-nums` untuk nomor slide dan jam |
| **Teks Proyektor (Jemaat)** | `'Plus Jakarta Sans', 'Inter', 'Segoe UI', sans-serif` | Default `64px` (700), `line-height: 1.25` | Dapat dikustomisasi per tema; wajib *text-shadow* tegas |
| **Teks OBS Lower-Third** | `'Plus Jakarta Sans', 'Inter', 'Segoe UI', sans-serif` | Default `40px` (700), `line-height: 1.2` | Maksimal 2 baris default, *auto-fit* untuk teks panjang |
| **Stage Display** | `'Inter', 'Segoe UI', system-ui, sans-serif` | Aktif `clamp(2.25rem, 5vw, 4.5rem)` (700); Next `clamp(1.25rem, 2.8vw, 2.25rem)` (500) | Kontras ekstrem untuk keterbacaan jarak jauh |
| **Kode / PIN / URL / Hotkey** | `'JetBrains Mono', 'Cascadia Code', monospace` | `12px–14px` (500) | Untuk PIN 4 digit, URL `/obs`, dan badge pintasan keyboard |

## 4. Token Tailwind CSS (`src/app.css`)

```css
@import "tailwindcss";

@theme {
  /* Surface & Border */
  --color-bg-base: #0b0e14;
  --color-bg-surface: #121722;
  --color-bg-elevated: #1a2130;
  --color-bg-hover: #242e42;
  --color-border-subtle: #263043;
  --color-border-strong: #3b4963;

  /* Typography */
  --color-text-primary: #f8fafc;
  --color-text-secondary: #94a3b8;
  --color-text-muted: #64748b;

  /* Broadcast Status */
  --color-state-live: #10b981;
  --color-state-accent: #3b82f6;
  --color-state-clear: #f59e0b;
  --color-state-black: #ef4444;
  --color-state-logo: #8b5cf6;
  --color-state-offline: #dc2626;

  /* Font Families */
  --font-sans: "Inter", "Segoe UI", system-ui, sans-serif;
  --font-display: "Plus Jakarta Sans", "Inter", "Segoe UI", sans-serif;
  --font-mono: "JetBrains Mono", "Cascadia Code", ui-monospace, monospace;

  /* Radius & Motion */
  --radius-panel: 0.75rem;
  --radius-card: 0.5rem;
  --radius-pill: 9999px;
  --ease-broadcast: cubic-bezier(0.22, 1, 0.36, 1);
}
```

## 5. Standar Komponen & Interaksi

- **Kartu Slide (Grid Padat ala FreeShow):** Thumbnail rasio 16:9 dalam grid 4 kolom (dapat diatur lewat *zoom slider* di bawah grid agar 12–16 slide terlihat sekaligus) dengan **garis aksen tipis di bagian bawah (*bottom accent bar*)** sesuai warna *Section Chip* ditambah nomor urut dan label bagian (`1 Verse`, `4 Chorus`, `13 Bridge`) tanpa *pill* besar yang memakan ruang. Slide yang sedang **Live** disorot border `2px solid #10B981` + badge `LIVE` ringkas; slide terpilih disorot border `2px solid #3B82F6`.
- **Banner Kunci Layar (Lock Indicator):** Saat `displayMode` berada di `BlackScreen` (merah `#EF4444`) atau `Logo` (ungu `#8B5CF6`), tampilkan banner mencolok di atas area kontrol Operator dan Mobile Remote bertuliskan **"LAYAR TERKUNCI: BLACK SCREEN — Klik untuk kembali Live"** agar operator tidak bingung saat berpindah slide di latar belakang.
- **Tombol Darurat (Clear / Black / Logo):** Harus selalu terlihat (tidak tersembunyi di menu dropdown), memiliki status aktif yang menyala penuh (*solid fill*), dan menampilkan badge pintasan keyboard global (misalnya `Ctrl+Alt+C`).
- **Indikator Koneksi WebSocket:** Pill kecil di pojok atas (`/obs` tidak menampilkan pill ini agar layar streaming bersih; tampil hanya di `Operator`, `Stage`, dan `Remote`): hijau = terhubung, kuning berkedip = menyambung ulang (*reconnecting*), merah = terputus.
- **Aksesibilitas & Fokus:** Seluruh elemen interaktif wajib memiliki `focus-visible:outline-2 focus-visible:outline-state-accent` agar navigasi keyboard di desktop tetap jelas.

## 6. Standar 5 Permukaan Tampilan

### 6.1 Operator Desktop (`/`)
- **Top Bar (`h-11`):** Tab mode ringkas khusus MVP (`Show`, `Edit`, `Stage`) di kiri/tengah; di kanan terdapat pemilih monitor Proyektor + toggle **Live Projector**, indikator jumlah remote terhubung, tombol **QR & PIN**, toggle **Mode Hemat GPU**, dan ikon **Pengaturan**.
- **Area Kerja Utama (3 Kolom Padat *Edge-to-Edge*):**
  1. **Kolom Kiri (`w-64`–`w-72`, Jadwal Ibadah / Schedule):** Fokus penuh pada daftar jadwal ibadah yang dikelompokkan berdasarkan sesi (*Welcome*, *Pujian*, *Firman*), mendukung *drag-and-drop* dan tombol `+ Pengumuman`.
  2. **Kolom Tengah (`flex-1`, Grid Slide Padat):** Grid thumbnail 16:9 (default 4 kolom dengan *zoom slider* di bilah bawah grid) menampilkan seluruh slide lagu/ayat secara padat dengan *bottom accent bar* berkode warna.
  3. **Kolom Kanan (`w-80`–`w-96`, Live Preview, Kontrol, & Groups):**
     - **Live Preview 16:9 dengan Toggle `Proyektor | OBS`:** Memungkinkan operator mengintip pratinjau *lower-third* OBS di atas pola transparan (*checkerboard*) secara langsung; jika **Mode Hemat GPU** aktif, pratinjau video dijeda.
     - **Bar Kontrol Darurat & Navigasi:** Tombol **Clear All** yang mencolok, bar kontrol per lapisan (**Clear Text**, **Black Screen**, **Logo**), navigasi `Prev`/`Next`, serta tombol 1-klik **Salin URL `/obs`** dan **`/stage`**.
     - **Panel Groups (Kanan Bawah):** Daftar tombol lompat cepat ke bagian lagu (*Verse*, *Chorus*, *Bridge*, *Ending*) pada item aktif.
- **Laci Bawah (*Collapsible Bottom Drawer*):** Menampung tab **Songs**, **Scripture (Alkitab TB)**, **Media**, dan **Themes (Proyektor & OBS)** beserta kotak **Live Search** di kanan bawah laci dan tombol **Impor TXT/JSON**. Laci dapat dilipat saat ibadah berlangsung agar grid slide di tengah lebih lega.

### 6.2 Proyektor Fullscreen (`/projector`)
- Jendela tanpa bingkai (*borderless fullscreen*), kursor disembunyikan (`cursor: none`), `overflow: hidden`.
- **Safe Area:** Padding minimal `8%` di seluruh sisi agar teks tidak terpotong oleh *overscan* proyektor/TV gereja.
- **Keterbacaan:** Teks rata tengah secara default dengan `text-shadow: 0 4px 16px rgba(0, 0, 0, 0.75)` dan kontras tinggi di atas gambar/video latar belakang.
- **Transisi:** *Crossfade* `opacity` 180 ms (`ease-broadcast`). Saat `ClearText`: teks fade-out sementara latar belakang tetap tampil; saat `BlackScreen`: overlay hitam `#000000` penuh; saat `Logo`: gambar logo terpusat di atas latar hitam/tema.

### 6.3 OBS Overlay (`/obs`)
- **Wajib Transparan Penuh:** `html, body { background: transparent !important; margin: 0; overflow: hidden; }`. Tidak boleh ada elemen UI kontrol, scrollbar, atau indikator status koneksi di kanvas `/obs`.
- **Tata Letak Lower-Third (Tanpa Kotak Kaku):** Posisi menempel bawah (`bottom: 48px`, `left: 5%`, `right: 5%`), teks putih tebal dengan **outline tipis (`-webkit-text-stroke`) + *drop-shadow* gelap tegas** (`0 2px 8px rgba(0, 0, 0, 0.9)`) agar 100% terbaca di atas sorotan kamera terang tanpa background penuh. Mendukung opsi tambahan berupa **gradien gelap tipis dari tepi bawah layar** (`linear-gradient(to top, rgba(0, 0, 0, 0.65), transparent)`) atau *backdrop* lembut opsional (`rgba(11, 14, 20, 0.55)`, `border-radius: 12px`).
- **Auto-Fit Teks Panjang:** Default maksimal 2 baris; jika lirik atau ayat Alkitab melebihi 2 baris, ukuran font otomatis mengecil bertahap hingga batas minimum keterbacaan (`24px`) agar tidak menutupi wajah pembicara/pemusik di kamera OBS.
- **Mode Clear / Black / Logo:** Pada ketiga mode ini, seluruh teks dan *backdrop* *lower-third* langsung memudar (`opacity: 0`, 150 ms) sehingga kanvas OBS kembali 100% transparan.

### 6.4 Stage Display (`/stage`)
- **Latar Hitam Pekat (`#000000`):** Meminimalkan pantulan cahaya di panggung.
- **Struktur 3 Zona Vertikal:**
  1. **Header (`10%` tinggi):** Label bagian lagu aktif (misalnya `CHORUS • 2/6`) di kiri, jam digital besar (`HH:MM:SS`, `tabular-nums`) di kanan, plus indikator status koneksi.
  2. **Zona Lirik Aktif (`65%` tinggi):** Teks putih `#FFFFFF` berukuran sangat besar, rata kiri atau tengah, kontras maksimal.
  3. **Zona Pratinjau Berikutnya (`25%` tinggi):** Dipisahkan garis halus `#263043`, berlabel `NEXT:` dengan teks warna kuning lembut `#FDE68A` atau abu terang `#94A3B8` agar pemusik bisa bersiap sebelum pergantian bait.

### 6.5 Mobile Remote (`/remote`)
- **Layout *Flat-Dark Touch-First* (Hierarki ala EasyWorship Remote, `max-w-md mx-auto min-h-dvh`):** Seluruh permukaan memakai palet gelap modern (`#0B0E14`–`#1A2130`) tanpa gradien mengilap.
- **Layar Login PIN:** Input 4 kotak angka besar (`inputmode="numeric"`), tombol masuk penuh lebar, dan pesan kesalahan jelas bila PIN salah atau terkena *rate limit* (`429`).
- **Sticky Top Utility Bar:** Menu pemilih item jadwal + judul lagu aktif di kiri, indikator koneksi WebSocket, dan 3 tombol darurat sejajar **Logo | Black | Clear** (`min-h-[40px]`) di kanan atas agar aman dari sentuhan jempol tidak sengaja saat navigasi slide, diikuti **Lock Banner** mencolok bila `BlackScreen` atau `Logo` terkunci.
- **Live Visual Preview 16:9 (Ringan):** Tepat di bawah bar atas, menampilkan pratinjau slide aktif secara visual menggunakan render teks + CSS tema (bukan *video stream*) agar latensi tetap `< 50 ms` dan hemat baterai/GPU.
- **Navigation Strip:** Bar horizontal tepat di bawah pratinjau berisi tombol **`◀ PREV`** di kiri, info **`Slide X of Y` + nama bagian lagu** di tengah, dan tombol **`NEXT ▶`** ekstra lega (`min-h-[56px]`) di kanan.
- **Section Jump Chips & Daftar Slide Padat:** Baris *chips* lompat cepat bagian lagu (*Verse*, *Chorus*, *Bridge*) diikuti daftar slide vertikal padat dengan thumbnail mini di kiri dan teks lirik di kanan, dengan sorotan penuh satu baris (*full-width highlight*) pada slide aktif.

## 7. Governance

- Seluruh komponen Svelte di `src/views/` dan `src/components/` MUST menggunakan token warna, tipografi, dan pola status dari dokumen ini.
- Penambahan permukaan UI baru atau perubahan warna status broadcast wajib memperbarui `DESIGN.md` agar seluruh tampilan tetap seragam.

### Changelog
- **v1.1.0 (2026-12-20):** Pembaruan tata letak Operator Desktop ke pola grid padat + laci bawah ala FreeShow (dengan toggle pratinjau `Proyektor | OBS`), Mobile Remote ke hierarki pratinjau 16:9 + bar atas `Logo/Black/Clear` ala EasyWorship Remote versi *flat-dark*, serta standar keterbacaan *lower-third* OBS tanpa kotak kaku.
- **v1.0.0 (2026-12-20):** Standar sistem desain UI awal.
