# Data Model: Core Worship Presenter, OBS Overlay & Mobile Remote (MVP)

**Feature ID:** 001-core-presenter-obs-remote
**Date:** 2026-12-20
**Plan Reference:** `specs/001-core-presenter-obs-remote/plan.md`

## 1. SQLite Configuration

```sql
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
PRAGMA synchronous = NORMAL;
```

## 2. Relational Schema & FTS5 Indexes

### 2.1 Songs & Sections (`FR-001`, `FR-002`)

```sql
CREATE TABLE songs (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    author TEXT,
    copyright TEXT,
    default_theme_id TEXT REFERENCES themes(id) ON DELETE SET NULL,
    full_lyrics_cache TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE song_sections (
    id TEXT PRIMARY KEY,
    song_id TEXT NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
    section_type TEXT NOT NULL,
    label TEXT NOT NULL,
    sort_order INTEGER NOT NULL,
    slides_json TEXT NOT NULL
);

CREATE INDEX idx_song_sections_song_order ON song_sections(song_id, sort_order);

CREATE VIRTUAL TABLE songs_fts USING fts5(
    song_id UNINDEXED,
    title,
    full_lyrics_cache,
    tokenize = 'unicode61 remove_diacritics 2'
);
```

*Catatan sinkronisasi:* Setiap kali `save_song` atau `delete_song` dipanggil di `songs_repo.rs` dalam satu transaksi SQLite, `full_lyrics_cache` digabung dari seluruh `song_sections` dan baris terkait di `songs_fts` diperbarui/dihapus secara atomik.

### 2.2 Bible Verses — Single Indonesian Translation MVP (`FR-011`)

```sql
CREATE TABLE bible_verses (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    translation TEXT NOT NULL DEFAULT 'TB',
    book_number INTEGER NOT NULL,
    book_name TEXT NOT NULL,
    book_aliases TEXT NOT NULL DEFAULT '',
    chapter INTEGER NOT NULL,
    verse INTEGER NOT NULL,
    text TEXT NOT NULL
);

CREATE UNIQUE INDEX idx_bible_ref ON bible_verses(translation, book_number, chapter, verse);
CREATE INDEX idx_bible_book_name ON bible_verses(book_name, chapter, verse);

CREATE VIRTUAL TABLE bible_verses_fts USING fts5(
    verse_id UNINDEXED,
    book_name,
    text,
    tokenize = 'unicode61 remove_diacritics 2'
);
```

### 2.3 Schedules & Schedule Items (`FR-003`)

```sql
CREATE TABLE schedules (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    service_date TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE schedule_items (
    id TEXT PRIMARY KEY,
    schedule_id TEXT NOT NULL REFERENCES schedules(id) ON DELETE CASCADE,
    item_type TEXT NOT NULL,
    title TEXT NOT NULL,
    reference_id TEXT,
    payload_json TEXT NOT NULL,
    theme_id TEXT REFERENCES themes(id) ON DELETE SET NULL,
    sort_order INTEGER NOT NULL
);

CREATE INDEX idx_schedule_items_order ON schedule_items(schedule_id, sort_order);
```

### 2.4 Themes — Dual-Layout Independent Styling (`FR-006`, `FR-007`)

```sql
CREATE TABLE themes (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    is_default INTEGER NOT NULL DEFAULT 0,
    projector_style_json TEXT NOT NULL,
    obs_lower_third_style_json TEXT NOT NULL,
    logo_media_path TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
```

*Catatan aset media lokal (H-01):* Nilai `backgroundMedia` dan `logo_media_path` hanya menyimpan nama berkas tervalidasi (ekstensi `png`, `jpg`, `webp`, `mp4`, `webm`, tanpa path absolut/relatif) yang telah disalin melalui `import_media_asset` ke direktori `app_data_dir/media/` dan disajikan aman lewat `GET /media/:filename`.

## 3. In-Memory Runtime State (`PresentationState` & `RemoteSession`)

### `PresentationState` (Single Source of Truth)
*Aturan state:* Jika `displayMode` adalah `"BlackScreen"` atau `"Logo"`, perubahan `activeItemId`/`activeSlideIndex` tetap memperbarui `currentSlideText` dan `nextSlideText` untuk pratinjau operator/stage, namun `displayMode` **tidak berubah** hingga operator secara eksplisit mengirim `SetDisplayMode("Live")`. Sebaliknya, jika `displayMode` adalah `"ClearText"`, pemilihan slide baru otomatis mengembalikan `displayMode` ke `"Live"`.

### `RemoteSession` (PIN & Rate Limiting)
- `pin: String` — 4 digit acak saat aplikasi dibuka (dapat di-regenerate oleh operator).
- `valid_tokens: HashSet<String>` — Token acak yang diterbitkan setelah validasi PIN berhasil; dibersihkan otomatis saat `regenerate_remote_pin` dipanggil.
- `failed_attempts: HashMap<IpAddr, Vec<Instant>>` — Membatasi maksimal 5 kegagalan PIN dalam jendela 60 detik per IP klien lokal (HTTP `429 Too Many Requests`).

## 4. Import Formats (`FR-014`)

### 4.1 Impor Lagu JSON Sederhana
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

### 4.2 Impor Lagu Teks Biasa (`.txt`)
```text
Besar Setia-Mu

[Verse 1]
Besar setia-Mu, ya Tuhan Bapaku
Tiada bayang perubahan pada-Mu

[Chorus]
Besar setia-Mu, besar setia-Mu
Setiap pagi kulihat rahmat-Mu
```

### 4.3 Impor Alkitab JSON Sederhana (`.json`)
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
