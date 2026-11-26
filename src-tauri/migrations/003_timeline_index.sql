CREATE INDEX publications_year ON publications(json_extract(payload, '$.year'), id);
PRAGMA user_version=3;
