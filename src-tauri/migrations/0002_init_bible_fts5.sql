-- 0002_init_bible_fts5.sql
-- Offline Indonesian Bible (single translation MVP, e.g., TB) + FTS5 index

CREATE TABLE IF NOT EXISTS bible_verses (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    translation TEXT NOT NULL DEFAULT 'TB',
    book_number INTEGER NOT NULL,
    book_name TEXT NOT NULL,
    book_aliases TEXT NOT NULL DEFAULT '',
    chapter INTEGER NOT NULL,
    verse INTEGER NOT NULL,
    text TEXT NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_bible_ref
    ON bible_verses(translation, book_number, chapter, verse);

CREATE INDEX IF NOT EXISTS idx_bible_book_name
    ON bible_verses(book_name, chapter, verse);

CREATE VIRTUAL TABLE IF NOT EXISTS bible_verses_fts USING fts5(
    verse_id UNINDEXED,
    book_name,
    text,
    tokenize = 'unicode61 remove_diacritics 2'
);
