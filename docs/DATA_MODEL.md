# Data model and recovery

Migrations 001, 002, 003 and 004 are applied transactionally in sequence; existing version-1 libraries are upgraded without removing publications. `PRAGMA user_version` tracks the schema; newer schemas are rejected rather than modified. WAL and foreign keys are enabled on open, with a five-second busy timeout.

- `publications`: stable UUID, unique provider ID, normalized nullable unique DOI, searchable title/authors/abstract, serialized normalized record and save timestamp.
- `publication_metrics`: nullable citation count with publication FK, source and retrieval timestamp. Never substitutes zero for missing data.
- `publications_fts`: FTS5 external-content index maintained by insert/update/delete triggers. Local search quotes whitespace-separated tokens and combines them with AND; it is intentionally literal rather than exposing raw FTS syntax.
- `saved_searches` (migration 002): validated query, bounded seen-identifier baseline and optional last-checked timestamp, keyed by UUID. Limited to 100 saved searches and 1,000 identifiers per baseline.
- `provider_cache`: serialized validated query key, normalized response and expiration. Maximum 50 entries and 64 MiB of serialized payloads, one-hour TTL. Expired entries are ignored and pruned on insertion.

Authors, journals, topics and identifiers remain in normalized response JSON in the current schema. The remaining specification entities are planned migrations, not empty placeholder tables. There is no stored PDF content yet.

Backup/recovery procedure: close all app processes; preserve the whole data directory; copy from a known-good backup while closed. Never delete a damaged original. Inspect a copy with SQLite `PRAGMA integrity_check;`. If only FTS is damaged, a qualified maintainer can rebuild it on a backup copy with `INSERT INTO publications_fts(publications_fts) VALUES('rebuild');`. These are manual procedures; automatic backup/recovery is planned. Database errors are surfaced instead of silently resetting the library.

## Priority 1 compatibility additions

Publication JSON now optionally includes provider source records with identifiers, retrieval timestamps and original normalized fields. Missing metadata is filled without erasing source conflicts. Search responses add snapshot IDs, count classification and provider totals; queries optionally carry a snapshot ID or explicit refresh flag. Provider cursors remain internal and are not serialized. New fields default when reading existing saved records/monitors. No destructive migration or schema change is needed. Search cache keys use a new version prefix; previous cached pages cannot be mistaken for ranked snapshots. OS API credentials never enter this database.

## Priority 2 compatibility additions

Migration 004 adds `citation_cache(cache_key, payload, expires_at)` and its expiry index transactionally. Response/session keys are versioned; expired entries are ignored and pruned on insertion. Retention is 512 entries/32 MiB of serialized payloads, with a 12 MiB per-entry cap; this does not bound SQLite/WAL file overhead. Responses retain retrieval timestamps for 24 hours; graph sessions retain nodes, edges, root and progress for one hour. Version-3 migration regression coverage preserves existing saved records.

Publication JSON optionally includes `research_metrics`: nullable FWCI, citation percentile, primary topic/subfield, source and retrieval time. Deserialization defaults preserve older records; no metric is synthesized from missing data. Graph progress/session fields are additive. API credentials remain outside SQLite.
