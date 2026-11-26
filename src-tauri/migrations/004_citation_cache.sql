CREATE TABLE citation_cache (
    cache_key TEXT PRIMARY KEY,
    payload TEXT NOT NULL,
    expires_at INTEGER NOT NULL
);
CREATE INDEX citation_cache_expiry ON citation_cache(expires_at);
PRAGMA user_version=4;
