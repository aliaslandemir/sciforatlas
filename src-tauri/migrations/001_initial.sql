CREATE TABLE publications (
 id TEXT PRIMARY KEY, provider_id TEXT NOT NULL UNIQUE, doi TEXT UNIQUE,
 title TEXT NOT NULL, authors TEXT NOT NULL, abstract_text TEXT NOT NULL DEFAULT '',
 payload TEXT NOT NULL, saved_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE VIRTUAL TABLE publications_fts USING fts5(title, authors, abstract_text, content='publications', content_rowid='rowid');
CREATE TRIGGER publications_ai AFTER INSERT ON publications BEGIN
 INSERT INTO publications_fts(rowid,title,authors,abstract_text) VALUES(new.rowid,new.title,new.authors,new.abstract_text);
END;
CREATE TRIGGER publications_ad AFTER DELETE ON publications BEGIN
 INSERT INTO publications_fts(publications_fts,rowid,title,authors,abstract_text) VALUES('delete',old.rowid,old.title,old.authors,old.abstract_text);
END;
CREATE TRIGGER publications_au AFTER UPDATE ON publications BEGIN
 INSERT INTO publications_fts(publications_fts,rowid,title,authors,abstract_text) VALUES('delete',old.rowid,old.title,old.authors,old.abstract_text);
 INSERT INTO publications_fts(rowid,title,authors,abstract_text) VALUES(new.rowid,new.title,new.authors,new.abstract_text);
END;
CREATE TABLE publication_metrics (
 publication_id TEXT NOT NULL REFERENCES publications(id) ON DELETE CASCADE,
 source TEXT NOT NULL, retrieved_at TEXT NOT NULL, citations INTEGER,
 PRIMARY KEY(publication_id,source,retrieved_at)
);
CREATE TABLE provider_cache (cache_key TEXT PRIMARY KEY, payload TEXT NOT NULL, expires_at INTEGER NOT NULL);
CREATE INDEX cache_expiry ON provider_cache(expires_at);
CREATE INDEX publications_saved ON publications(saved_at DESC);
PRAGMA user_version=1;
