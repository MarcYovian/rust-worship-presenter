# Feature Specification: Core Worship Presenter, OBS Overlay & Mobile Remote (MVP)

**Feature ID:** 001-core-presenter-obs-remote
**Created:** 2026-12-20
**Status:** Clarified

## 1. Overview & Problem Statement

Tim multimedia ibadah sering kali hanya memiliki satu komputer untuk menjalankan perangkat lunak presentasi lirik (seperti EasyWorship) sekaligus siaran langsung melalui OBS Studio. Pada situasi tersebut, berpindah-pindah jendela di satu komputer sangat rentan mengganggu siaran, sementara operator tidak selalu bisa duduk di depan komputer sepanjang ibadah.

Fitur inti pertama (MVP) ini menghadirkan aplikasi desktop presentasi lirik dan ibadah yang ringan, bekerja sepenuhnya secara luring (*offline*), mampu menampilkan lirik secara bersamaan ke layar proyektor dan overlay transparan OBS Studio dengan tata letak independen, serta dapat dikontrol dari ponsel melalui browser di jaringan Wi-Fi lokal tanpa instalasi aplikasi tambahan.

## 2. User Scenarios & Testing

### User Story 1 - Manajemen Lagu, Jadwal Ibadah, & Proyeksi Layar Penuh (Priority: P1)

Sebagai operator ibadah, saya ingin mengelola bank lagu, menyusun urutan jadwal ibadah (*Schedule*), mencari lagu dengan cepat, dan menampilkan lirik secara layar penuh ke monitor proyektor agar jemaat di ruangan dapat membaca lirik dengan jelas.

**Why this priority:** Merupakan fungsi utama aplikasi presentasi ibadah; tanpa proyeksi lirik yang andal, aplikasi tidak dapat digunakan di ruang ibadah.

**Independent Test:** Dapat diuji secara mandiri dengan membuat satu lagu berisi beberapa bagian (*Verse*, *Chorus*), memasukkannya ke jadwal, membuka jendela proyektor di monitor kedua, berpindah antar slide, serta menekan tombol *Clear Text*, *Black Screen*, dan *Logo*.

**Acceptance Scenarios:**
1. **Given** operator berada di jendela kontrol utama dan monitor kedua terhubung, **When** operator memilih slide lirik dari jadwal atau bank lagu, **Then** teks lirik tampil secara layar penuh di monitor proyektor dengan tema latar belakang yang dipilih.
2. **Given** bank lagu berisi ratusan lagu, **When** operator mengetikkan potongan judul atau penggalan lirik di kotak pencarian, **Then** daftar lagu yang relevan langsung muncul secara instan tanpa perlu menekan tombol muat ulang.
3. **Given** lirik sedang tampil di proyektor, **When** operator menekan tombol **Clear Text**, **Black Screen**, atau **Logo**, **Then** proyektor langsung menampilkan latar belakang kosong, layar hitam penuh, atau gambar logo sesuai tombol yang ditekan.

### User Story 2 - Overlay Lirik Transparan untuk OBS Studio (Dual-Layout) (Priority: P1)

Sebagai operator siaran langsung di satu komputer, saya ingin menampilkan lirik yang sedang aktif ke OBS Studio dalam format *lower-third* berlatar transparan secara bersamaan dengan tampilan proyektor, cukup dari satu aksi pemilihan slide.

**Why this priority:** Menjawab kebutuhan utama integrasi OBS pada satu komputer tanpa perlu menangkap jendela (*window capture*) secara manual atau memotong tampilan proyektor.

**Independent Test:** Dapat diuji dengan menambahkan alamat overlay lokal ke dalam sumber tampilan OBS Studio, lalu mengganti slide di aplikasi desktop dan memverifikasi bahwa proyektor menampilkan tata letak penuh sementara OBS menampilkan teks *lower-third* berlatar transparan secara sinkron.

**Acceptance Scenarios:**
1. **Given** OBS Studio telah terhubung ke alamat overlay lokal aplikasi, **When** operator memilih slide lirik di aplikasi desktop, **Then** OBS menampilkan teks lirik di bagian bawah layar (*lower-third*) dengan latar transparan secara bersamaan dengan perubahan di proyektor.
2. **Given** lirik sedang tampil di OBS, **When** operator menekan **Clear Text** atau **Black Screen**, **Then** teks lirik pada overlay OBS langsung menghilang hingga kembali transparan tanpa menutupi tampilan kamera.
3. **Given** operator menyesuaikan gaya tema (ukuran huruf, warna teks, bayangan, atau jumlah baris maksimal *lower-third*), **When** perubahan disimpan, **Then** tampilan OBS segera mencerminkan gaya baru tanpa memengaruhi tata letak layar proyektor.

### User Story 3 - Kontrol Jarak Jauh via Browser HP (1-Scan + PIN) (Priority: P1)

Sebagai operator yang mobile atau menjalankan satu komputer tanpa asisten, saya ingin mengontrol perpindahan slide, memilih bagian lagu, dan mengaktifkan tombol darurat melalui browser di HP pada jaringan Wi-Fi lokal dengan cara memindai QR code.

**Why this priority:** Merupakan pembeda inti yang memungkinkan skenario satu komputer berjalan praktis dari mana saja di dalam ruangan tanpa perlu menginstal aplikasi tambahan di HP.

**Independent Test:** Dapat diuji dengan memindai QR code dari aplikasi desktop menggunakan ponsel di jaringan Wi-Fi yang sama, memasukkan PIN sesi, lalu menekan tombol *Next*, *Prev*, memilih bagian lagu, dan *Clear* sambil memantau perubahan sinkron di proyektor dan OBS.

**Acceptance Scenarios:**
1. **Given** layanan remote lokal aktif di desktop dan menampilkan QR code beserta PIN sesi 4 digit, **When** operator memindai QR code dari HP di Wi-Fi yang sama dan memasukkan PIN yang benar, **Then** antarmuka remote terbuka dan menampilkan jadwal aktif beserta daftar slide lagu yang sedang berjalan.
2. **Given** operator sudah masuk ke halaman remote di HP, **When** operator mengetuk tombol **Next**, **Prev**, bagian lagu tertentu (*Verse*/*Chorus*/*Bridge*), atau **Clear**/**Black**/**Logo**, **Then** proyektor, OBS overlay, dan pratinjau desktop langsung berpindah secara sinkron.
3. **Given** perangkat lain di Wi-Fi yang sama membuka alamat remote, **When** pengguna memasukkan PIN yang salah atau belum memasukkan PIN, **Then** sistem menolak seluruh perintah kontrol dan tidak mengubah tampilan proyektor maupun OBS.

### User Story 4 - Pencarian & Proyeksi Ayat Alkitab Luring (Priority: P2)

Sebagai operator ibadah, saya ingin mencari ayat Alkitab berdasarkan referensi (kitab, pasal, ayat) atau kata kunci teks secara luring (*offline*) dan menampilkannya ke proyektor serta overlay OBS.

**Why this priority:** Ayat Alkitab adalah bagian rutin dalam ibadah selain lirik lagu, namun MVP proyeksi lagu tetap dapat diuji lebih dulu jika data Alkitab disiapkan terpisah.

**Independent Test:** Dapat diuji dengan mengetik referensi seperti "Yohanes 3:16" atau kata kunci teks, menambahkan ayat ke jadwal atau langsung menampilkannya, dan memverifikasi ayat beserta label referensinya tampil di proyektor dan OBS.

**Acceptance Scenarios:**
1. **Given** koleksi teks Alkitab lokal tersedia, **When** operator mengetik referensi singkat (misalnya `Yoh 3:16`) atau potongan kalimat ayat, **Then** sistem menampilkan ayat yang cocok secara instan beserta pilihan untuk langsung memproyeksikannya.
2. **Given** operator memilih satu atau rentang ayat Alkitab, **When** ayat ditampilkan ke *live*, **Then** teks ayat dan nama referensi kitab-pasal-ayat tampil rapi di proyektor maupun *lower-third* OBS.

### User Story 5 - Stage Display & Ergonomi Operasional Satu Komputer (Priority: P2)

Sebagai *worship leader*/pemusik dan operator satu komputer, saya ingin halaman *Stage Display* yang menampilkan lirik aktif, bocoran slide berikutnya, serta jam, ditambah pintasan keyboard global dan mode hemat grafis di desktop agar komputer tidak melambat saat OBS berjalan.

**Why this priority:** Meningkatkan kenyamanan tim panggung dan keandalan operasional satu komputer saat siaran langsung berlangsung.

**Independent Test:** Dapat diuji dengan membuka halaman *Stage Display* di perangkat terpisah (tablet/HP), mengaktifkan mode hemat pratinjau di desktop, serta menekan pintasan keyboard saat jendela aktif berada di OBS.

**Acceptance Scenarios:**
1. **Given** halaman *Stage Display* dibuka di browser perangkat panggung, **When** operator mengganti slide, **Then** *Stage Display* menampilkan teks slide aktif, pratinjau slide berikutnya, dan penunjuk waktu secara sinkron tanpa memerlukan PIN kontrol dan tanpa kemampuan mengubah slide.
2. **Given** fokus jendela komputer sedang berada di OBS Studio, **When** operator menekan pintasan keyboard global (seperti tombol lanjut/kembali slide atau *Clear Text*), **Then** aplikasi presentasi tetap mengeksekusi perpindahan slide tanpa harus memindahkan fokus dari OBS.
3. **Given** operator mengaktifkan mode hemat resource saat siaran langsung, **When** latar belakang video animasi diputar di proyektor, **Then** pratinjau animasi di jendela kontrol operator dijeda atau ditampilkan statis untuk mengurangi beban grafis komputer.

## 3. Edge Cases

- **Monitor proyektor terputus tiba-tiba:** Jendela proyektor tidak boleh membuat aplikasi *crash*; aplikasi harus tetap beroperasi untuk OBS dan mengizinkan operator memilih ulang monitor target saat kabel terpasang kembali.
- **Koneksi Wi-Fi HP terputus sementara:** Halaman remote HP dan *Stage Display* harus menampilkan indikator status koneksi terputus serta menyambung ulang secara otomatis dan menyinkronkan slide terbaru begitu jaringan pulih.
- **Lirik terlalu panjang untuk *lower-third* OBS:** Sistem harus membagi atau menyesuaikan ukuran teks secara otomatis agar tidak terpotong di luar layar atau menutupi sebagian besar area kamera OBS.
- **Status Clear Text / Black Screen / Logo sedang aktif lalu operator pindah slide:** Saat mode Black Screen atau Logo aktif, tampilan proyektor dan OBS tetap terkunci hingga operator mematikannya secara manual (slide baru hanya diperbarui di latar belakang, disertai indikator visual mencolok di desktop dan HP). Sebaliknya, saat mode Clear Text aktif lalu operator memilih slide baru, sistem otomatis kembali ke mode Live dan menampilkan teks slide yang baru dipilih.
- **Pencarian tanpa hasil atau jadwal kosong:** Sistem menampilkan pesan kosong yang informatif dan mencegah navigasi *Next*/*Prev* menyebabkan kesalahan sistem.
- **Percobaan PIN salah berulang kali:** Sistem membatasi percobaan PIN yang gagal secara beruntun dalam jangka waktu singkat untuk mencegah gangguan di jaringan Wi-Fi publik/gereja.

## 4. Requirements

### Functional Requirements

- **FR-001:** Sistem MUST menyediakan CRUD (tambah, lihat, ubah, hapus) bank lagu secara lokal dengan dukungan penandaan struktur bagian lagu (*Verse*, *Chorus*, *Pre-Chorus*, *Bridge*, *Ending*).
- **FR-002:** Sistem MUST menyediakan pencarian cepat (*live search*) pada bank lagu berdasarkan judul maupun penggalan teks lirik.
- **FR-003:** Sistem MUST memungkinkan operator menyusun, mengurutkan ulang, menyimpan, dan memuat kembali daftar jadwal ibadah (*Schedule*) yang berisi lagu, ayat Alkitab, atau teks pengumuman.
- **FR-004:** Sistem MUST mendukung tampilan keluaran multi-monitor dengan jendela kontrol operator terpisah dari jendela proyektor layar penuh.
- **FR-005:** Sistem MUST menyediakan kontrol instan **Clear Text**, **Black Screen**, dan **Logo** yang langsung memengaruhi tampilan proyektor serta overlay OBS secara konsisten. Saat **Black Screen** atau **Logo** aktif, pemilihan slide baru MUST tetap mempertahankan layar dalam kondisi terkunci hingga operator mematikannya secara manual; sedangkan saat **Clear Text** aktif, pemilihan slide baru MUST otomatis mengembalikan tampilan ke mode **Live**.
- **FR-006:** Sistem MUST mendukung kustomisasi tema tampilan proyektor (gambar latar, video *looping*, warna solid, font, ukuran, perataan, dan bayangan teks) secara terpisah dari gaya tampilan *lower-third* OBS.
- **FR-007:** Sistem MUST menyediakan alamat tampilan overlay lokal khusus OBS dengan latar transparan dan tata letak *lower-third* yang tersinkronisasi secara waktu nyata dari slide aktif yang sama dengan proyektor.
- **FR-008:** Sistem MUST menyediakan antarmuka kontrol jarak jauh berbasis browser untuk HP di jaringan lokal dengan kemampuan navigasi *Next*/*Prev*, memilih item jadwal, melompat ke bagian lagu tertentu, dan mengaktifkan **Clear**/**Black**/**Logo**.
- **FR-009:** Sistem MUST menampilkan QR code alamat lokal dan PIN sesi pada jendela desktop untuk menghubungkan HP dengan cepat serta memverifikasi otorisasi setiap perintah kontrol dari remote HP.
- **FR-010:** Sistem MUST menyediakan tampilan panggung (*Stage Display*) bersifat *read-only* berbasis browser yang menampilkan lirik aktif, pratinjau slide berikutnya, dan jam saat ini.
- **FR-011:** Sistem MUST mendukung pencarian dan proyeksi ayat Alkitab secara luring berdasarkan referensi (kitab, pasal, ayat) maupun kata kunci teks, dengan dukungan satu terjemahan bahasa Indonesia pada MVP (misalnya Terjemahan Baru / TB).
- **FR-012:** Sistem MUST mendukung pintasan keyboard global untuk aksi operasional inti (slide berikutnya, slide sebelumnya, *Clear Text*) yang tetap berfungsi saat fokus jendela sistem operasi berada di aplikasi lain seperti OBS.
- **FR-013:** Sistem MUST menyediakan opsi mode hemat grafis pada jendela operator (menonaktifkan pratinjau video animasi) untuk memprioritaskan performa saat berjalan bersama OBS di satu komputer.
- **FR-014:** Sistem MUST mendukung impor data bank lagu dan teks Alkitab awal dalam format teks biasa atau JSON sederhana pada MVP.

### Scope Boundaries (MVP)

- **Target Sistem Operasi (MVP):** Mendukung desktop **Windows 10/11** dan **Linux (Ubuntu)** (pengembangan dilakukan di Ubuntu dengan keluaran installer Windows dan Linux). Dukungan penuh untuk pintasan keyboard global dan penempatan otomatis jendela multi-monitor berlaku di Windows 10/11 serta sesi Linux X11 (catatan: pada Linux Wayland, sistem operasi membatasi pintasan global dan pemosisian jendela lintas monitor).
- **Ditunda ke Fase 2:** Kontrol scene OBS dua arah (mengganti scene kamera atau mute/unmute audio OBS dari aplikasi desktop/HP) tidak masuk MVP; MVP berfokus pada overlay lirik transparan.

### Non-Functional Requirements

- **NFR-001 (Latensi Sinkronisasi):** Perubahan slide dari desktop maupun remote HP MUST tercermin di proyektor, OBS overlay, dan *Stage Display* dalam waktu kurang dari 50 ms pada jaringan lokal normal.
- **NFR-002 (Kecepatan Pencarian):** Pencarian lagu dan ayat Alkitab lokal MUST menampilkan hasil dalam waktu kurang dari 100 ms untuk ribuan entri.
- **NFR-003 (Operasi Luring):** Seluruh fitur inti (bank lagu, Alkitab, proyektor, OBS overlay, remote HP, *Stage Display*) MUST berfungsi 100% tanpa koneksi internet.
- **NFR-004 (Keamanan Jaringan Lokal):** Layanan lokal hanya berjalan di jaringan lokal (LAN/localhost); seluruh endpoint mutasi kontrol wajib terproteksi PIN sesi, sementara endpoint tampilan (`/obs`, `/stage`) bersifat *read-only*.
- **NFR-005 (Pemulihan Koneksi):** Klien browser (OBS overlay, Remote HP, *Stage Display*) MUST melakukan penyambungan ulang otomatis (*auto-reconnect*) tanpa memerlukan muat ulang halaman manual apabila koneksi lokal sempat terputus.

### Key Entities

- **Song:** Entitas lagu ibadah dengan atribut judul, penulis/hak cipta (opsional), daftar bagian lagu terurut, dan tema bawaan opsional.
- **SongSection:** Bagian struktural di dalam lagu (label seperti *Verse 1*, *Chorus*, *Bridge*) yang berisi satu atau beberapa slide teks lirik.
- **BibleVerse:** Entitas ayat Alkitab lokal dengan atribut versi terjemahan, nama kitab, nomor pasal, nomor ayat, dan teks ayat.
- **Schedule:** Daftar sesi ibadah bernama dan bertanggal yang memuat kumpulan **ScheduleItem** (referensi lagu, ayat Alkitab, atau teks pengumuman) secara berurutan.
- **Theme:** Konfigurasi visual tampilan (jenis latar belakang, sumber media/warna, tipografi, warna teks, bayangan, margin, serta konfigurasi gaya terpisah untuk proyektor dan *lower-third* OBS).
- **PresentationState:** Status tunggal waktu nyata yang mencerminkan item jadwal aktif, indeks slide aktif, teks aktif, teks slide berikutnya, serta status tampilan (*Live*, *Clear Text*, *Black Screen*, *Logo*).
- **RemoteSession:** Sesi kontrol jarak jauh lokal yang menyimpan PIN sesi aktif, status validitas koneksi klien remote, dan batas percobaan autentikasi.

## 5. Success Criteria

- **SC-001:** Operator dapat menyiapkan jadwal berisi 5 lagu, menghubungkan OBS overlay dan remote HP lewat 1 kali scan QR code, lalu menjalankan presentasi penuh dari awal hingga akhir dalam waktu persiapan kurang dari 5 menit.
- **SC-002:** Selama simulasi ibadah 60 menit pada satu komputer bersama OBS Studio yang sedang merekam/streaming, perpindahan slide dari desktop maupun HP tetap sinkron di proyektor dan OBS (< 50 ms) tanpa menyebabkan *crash* atau *frame drop* yang dipicu aplikasi presentasi.
- **SC-003:** Pencarian lagu dari potongan lirik maupun ayat Alkitab lokal mengembalikan hasil yang tepat dalam waktu kurang dari 100 ms tanpa koneksi internet.
- **SC-004:** Perangkat yang tidak memiliki PIN sesi tidak dapat mengubah slide atau mengaktifkan *Clear*/*Black*/*Logo*, sedangkan perangkat dengan PIN valid dapat mengambil alih kontrol secara instan.

## 6. Open Questions & Clarifications

None — seluruh klarifikasi MVP telah diselesaikan (2026-12-20):
- **Target OS MVP:** Windows 10/11 dan Linux (Ubuntu), dengan catatan sesi X11 disarankan di Linux untuk dukungan penuh pintasan global & multi-monitor.
- **Kontrol Scene OBS Dua Arah:** Ditunda ke Fase 2 (MVP fokus pada overlay lirik transparan).
- **Format Impor Awal:** Teks biasa / JSON sederhana untuk bank lagu dan teks Alkitab.
- **Terjemahan Alkitab MVP:** Satu terjemahan bahasa Indonesia (misalnya TB).
- **Perilaku Kunci Black Screen / Logo:** Tetap terkunci sampai dimatikan secara manual oleh operator.
