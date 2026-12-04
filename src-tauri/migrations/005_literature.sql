-- Preserve user-created saved searches as an inert archive; remove the active structure.
ALTER TABLE saved_searches RENAME TO archived_saved_searches;
CREATE TABLE literature_articles (
 cache_key TEXT PRIMARY KEY, content_hash TEXT NOT NULL, source TEXT NOT NULL,
 payload TEXT NOT NULL, analyzed_at TEXT NOT NULL
);
CREATE INDEX literature_hash ON literature_articles(content_hash);
CREATE TABLE literature_conversions (
 source TEXT PRIMARY KEY, content_hash TEXT NOT NULL, output TEXT NOT NULL, output_hash TEXT NOT NULL
);
PRAGMA user_version=5;
CREATE TABLE literature_last_articles (id TEXT PRIMARY KEY, payload TEXT NOT NULL);
CREATE TABLE literature_report (id INTEGER PRIMARY KEY CHECK(id=1), payload TEXT NOT NULL);
