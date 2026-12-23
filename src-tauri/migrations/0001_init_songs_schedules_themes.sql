-- 0001_init_songs_schedules_themes.sql
-- Core schema for Themes, Songs, Song Sections, Songs FTS5, and Schedules

CREATE TABLE IF NOT EXISTS themes (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    is_default INTEGER NOT NULL DEFAULT 0,
    projector_style_json TEXT NOT NULL,
    obs_lower_third_style_json TEXT NOT NULL,
    logo_media_path TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS songs (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    author TEXT,
    copyright TEXT,
    default_theme_id TEXT REFERENCES themes(id) ON DELETE SET NULL,
    full_lyrics_cache TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS song_sections (
    id TEXT PRIMARY KEY,
    song_id TEXT NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
    section_type TEXT NOT NULL,
    label TEXT NOT NULL,
    sort_order INTEGER NOT NULL,
    slides_json TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_song_sections_song_order
    ON song_sections(song_id, sort_order);

CREATE VIRTUAL TABLE IF NOT EXISTS songs_fts USING fts5(
    song_id UNINDEXED,
    title,
    full_lyrics_cache,
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TABLE IF NOT EXISTS schedules (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    service_date TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS schedule_items (
    id TEXT PRIMARY KEY,
    schedule_id TEXT NOT NULL REFERENCES schedules(id) ON DELETE CASCADE,
    item_type TEXT NOT NULL,
    title TEXT NOT NULL,
    reference_id TEXT,
    payload_json TEXT NOT NULL,
    theme_id TEXT REFERENCES themes(id) ON DELETE SET NULL,
    sort_order INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_schedule_items_order
    ON schedule_items(schedule_id, sort_order);

-- Seed default broadcast theme
INSERT OR IGNORE INTO themes (
    id,
    name,
    is_default,
    projector_style_json,
    obs_lower_third_style_json,
    logo_media_path,
    created_at,
    updated_at
) VALUES (
    'theme_default',
    'Default Worship Dark',
    1,
    '{"backgroundType":"solid","backgroundColor":"#0b0e14","backgroundMedia":null,"fontFamily":"Plus Jakarta Sans","fontSizePx":64,"textColor":"#ffffff","textAlign":"center","textShadow":"0 4px 16px rgba(0,0,0,0.75)","paddingPercent":8}',
    '{"fontFamily":"Plus Jakarta Sans","fontSizePx":40,"textColor":"#ffffff","maxLines":2,"autoFitLongText":true,"bottomMarginPx":48,"backdropMode":"none","backdropColor":"rgba(11,14,20,0.55)","backdropRadiusPx":12,"textShadow":"0 2px 8px rgba(0,0,0,0.9)"}',
    NULL,
    '2026-12-20T00:00:00Z',
    '2026-12-20T00:00:00Z'
);
