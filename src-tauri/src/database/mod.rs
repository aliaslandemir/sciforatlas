use crate::domain::{normalize_doi, Publication, SearchResult};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

pub struct Database {
    connection: Connection,
}
type DbResult<T> = Result<T, String>;
impl Database {
    pub fn open(path: &Path) -> DbResult<Self> {
        let connection = Connection::open(path).map_err(|e| e.to_string())?;
        connection
            .busy_timeout(std::time::Duration::from_secs(5))
            .map_err(|e| e.to_string())?;
        connection
            .execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL;")
            .map_err(|e| e.to_string())?;
        let version: u32 = connection
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if version > 4 {
            return Err(
                "This library was created by a newer sciforatlas version. Upgrade the application."
                    .into(),
            );
        }
        if version == 0 {
            connection
                .execute_batch("BEGIN IMMEDIATE;")
                .map_err(|e| e.to_string())?;
            connection
                .execute_batch(include_str!("../../migrations/001_initial.sql"))
                .map_err(|e| e.to_string())?;
            connection
                .execute_batch("COMMIT;")
                .map_err(|e| e.to_string())?;
        }
        if version < 2 {
            connection
                .execute_batch("BEGIN IMMEDIATE;")
                .map_err(|e| e.to_string())?;
            connection
                .execute_batch(include_str!("../../migrations/002_monitors.sql"))
                .map_err(|e| e.to_string())?;
            connection
                .execute_batch("COMMIT;")
                .map_err(|e| e.to_string())?;
        }
        if version < 3 {
            connection
                .execute_batch("BEGIN IMMEDIATE;")
                .map_err(|e| e.to_string())?;
            connection
                .execute_batch(include_str!("../../migrations/003_timeline_index.sql"))
                .map_err(|e| e.to_string())?;
            connection
                .execute_batch("COMMIT;")
                .map_err(|e| e.to_string())?;
        }
        if version < 4 {
            connection
                .execute_batch("BEGIN IMMEDIATE;")
                .map_err(|e| e.to_string())?;
            connection
                .execute_batch(include_str!("../../migrations/004_citation_cache.sql"))
                .map_err(|e| e.to_string())?;
            connection
                .execute_batch("COMMIT;")
                .map_err(|e| e.to_string())?;
        }
        Ok(Self { connection })
    }
    pub fn citation_get(&self, key: &str) -> DbResult<Option<String>> {
        self.connection
            .query_row(
                "SELECT payload FROM citation_cache WHERE cache_key=?1 AND expires_at>unixepoch()",
                [key],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())
    }
    pub fn citation_seed(&self, key: &str, payload: &str, ttl: u32) -> DbResult<()> {
        if self.citation_get(key)?.is_none() {
            self.citation_put(key, payload, ttl)?;
        }
        Ok(())
    }
    pub fn citation_put(&self, key: &str, payload: &str, ttl: u32) -> DbResult<()> {
        if payload.len() > 12 * 1024 * 1024 {
            return Err("Citation cache entry exceeds 12 MiB.".into());
        }
        self.connection
            .execute(
                "INSERT OR REPLACE INTO citation_cache VALUES(?1,?2,unixepoch()+?3)",
                params![key, payload, ttl.min(86400)],
            )
            .map_err(|e| e.to_string())?;
        self.connection.execute("DELETE FROM citation_cache WHERE expires_at<=unixepoch() OR cache_key IN (SELECT cache_key FROM (SELECT cache_key,row_number() OVER (ORDER BY rowid DESC) AS n,sum(length(CAST(payload AS BLOB))) OVER (ORDER BY rowid DESC) AS bytes FROM citation_cache) WHERE n>512 OR bytes>33554432)",[]).map_err(|e|e.to_string())?;
        Ok(())
    }
    pub fn timeline(
        &mut self,
        year: Option<u16>,
        page: u32,
    ) -> DbResult<crate::domain::TimelineResult> {
        if page == 0 || page > 1_000_000 {
            return Err("Invalid timeline page.".into());
        }
        let tx = self.connection.transaction().map_err(|e| e.to_string())?;
        let mut statement = tx.prepare("SELECT json_extract(payload,'$.year'),count(*) FROM publications GROUP BY json_extract(payload,'$.year') ORDER BY 1").map_err(|e|e.to_string())?;
        let years = statement
            .query_map([], |r| {
                Ok(crate::domain::YearCount {
                    year: r.get(0)?,
                    count: r.get(1)?,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let total = years
            .iter()
            .filter(|item| year.is_none() || item.year == year)
            .map(|item| item.count)
            .sum();
        let mut statement = tx.prepare("SELECT payload FROM publications WHERE ?1 IS NULL OR json_extract(payload,'$.year')=?1 ORDER BY json_extract(payload,'$.year') IS NULL,json_extract(payload,'$.year'),id LIMIT 25 OFFSET ?2").map_err(|e|e.to_string())?;
        let rows = statement
            .query_map(params![year, (page - 1) * 25], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        let publications = rows
            .map(|r| {
                serde_json::from_str(&r.map_err(|e| e.to_string())?).map_err(|e| e.to_string())
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(crate::domain::TimelineResult {
            years,
            publications,
            total,
            page,
        })
    }
    pub fn save(&mut self, mut p: Publication) -> DbResult<String> {
        if p.title.len() > 100_000
            || serde_json::to_vec(&p).map_err(|e| e.to_string())?.len() > 2 * 1024 * 1024
        {
            return Err("Publication metadata is too large.".into());
        }
        if ![
            "https://openalex.org/W",
            "https://doi.org/10.",
            "https://europepmc.org/article/",
        ]
        .iter()
        .any(|prefix| p.provider_id.starts_with(prefix))
        {
            return Err("Invalid publication provider identifier.".into());
        }
        p.doi = p.doi.as_deref().and_then(normalize_doi);
        let tx = self.connection.transaction().map_err(|e| e.to_string())?;
        let existing:Option<String>=tx.query_row("SELECT id FROM publications WHERE provider_id=?1 OR (doi IS NOT NULL AND doi=?2) LIMIT 1",params![p.provider_id,p.doi],|r|r.get(0)).optional().map_err(|e|e.to_string())?;
        p.id = existing.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let payload = serde_json::to_string(&p).map_err(|e| e.to_string())?;
        tx.execute("INSERT INTO publications(id,provider_id,doi,title,authors,abstract_text,payload) VALUES(?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(id) DO UPDATE SET title=excluded.title,authors=excluded.authors,abstract_text=excluded.abstract_text,payload=excluded.payload,doi=excluded.doi",params![p.id,p.provider_id,p.doi,p.title,p.authors.join("; "),p.abstract_text.as_deref().unwrap_or(""),payload]).map_err(|e|e.to_string())?;
        let citations = p
            .citations
            .map(i64::try_from)
            .transpose()
            .map_err(|_| "Citation count is too large.")?;
        tx.execute("INSERT OR REPLACE INTO publication_metrics(publication_id,source,retrieved_at,citations) VALUES(?1,?2,?3,?4)",params![p.id,p.metric_source,p.retrieved_at,citations]).map_err(|e|e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(p.id)
    }
    pub fn list(&self, text: &str, page: u32) -> DbResult<SearchResult> {
        if page == 0 || page > 1_000_000 || text.len() > 1000 {
            return Err("Invalid library search or page.".into());
        }
        let text = text.trim();
        // Literal tokens avoid executing arbitrary FTS operators and malformed user expressions.
        let fts = text
            .split_whitespace()
            .map(|s| format!("\"{}\"", s.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" AND ");
        let (count_sql, select_sql) = if text.is_empty() {
            ("SELECT count(*) FROM publications WHERE ?1=''","SELECT payload FROM publications WHERE ?1='' ORDER BY saved_at DESC,id LIMIT 25 OFFSET ?2")
        } else {
            ("SELECT count(*) FROM publications_fts WHERE publications_fts MATCH ?1","SELECT p.payload FROM publications_fts f JOIN publications p ON p.rowid=f.rowid WHERE publications_fts MATCH ?1 ORDER BY bm25(publications_fts),p.id LIMIT 25 OFFSET ?2")
        };
        let total = self
            .connection
            .query_row(count_sql, [&fts], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        let mut statement = self
            .connection
            .prepare(select_sql)
            .map_err(|e| e.to_string())?;
        let rows = statement
            .query_map(params![fts, (page - 1) * 25], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        let mut publications = Vec::new();
        for row in rows {
            publications.push(
                serde_json::from_str(&row.map_err(|e| e.to_string())?)
                    .map_err(|e| format!("Stored publication is damaged: {e}"))?,
            );
        }
        Ok(SearchResult {
            next_cursor: None,
            snapshot_id: None,
            count_kind: crate::domain::CountKind::Exact,
            provider_total: None,
            statuses: vec![],
            publications,
            total,
            page,
            per_page: 25,
            cached: false,
        })
    }
    pub fn list_monitors(&self) -> DbResult<Vec<crate::domain::Monitor>> {
        let mut statement = self
            .connection
            .prepare("SELECT payload FROM saved_searches ORDER BY id")
            .map_err(|e| e.to_string())?;
        let rows = statement
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        rows.map(|r| {
            serde_json::from_str(&r.map_err(|e| e.to_string())?).map_err(|e| e.to_string())
        })
        .collect()
    }
    pub fn save_monitor(&self, monitor: &crate::domain::Monitor) -> DbResult<()> {
        monitor.query.validate()?;
        if uuid::Uuid::parse_str(&monitor.id).is_err()
            || monitor.seen.len() > 1000
            || monitor.seen.iter().any(|s| s.len() > 1000)
            || monitor
                .checked_at
                .as_ref()
                .is_some_and(|s| chrono::DateTime::parse_from_rfc3339(s).is_err())
        {
            return Err("Invalid saved search.".into());
        }
        let count: u32 = self
            .connection
            .query_row(
                "SELECT count(*) FROM saved_searches WHERE id<>?1",
                [&monitor.id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        if count >= 100 {
            return Err("Saved search limit: 100. Remove an old search first.".into());
        }
        self.connection.execute("INSERT INTO saved_searches(id,payload) VALUES(?1,?2) ON CONFLICT(id) DO UPDATE SET payload=excluded.payload",params![monitor.id,serde_json::to_string(monitor).map_err(|e|e.to_string())?]).map_err(|e|e.to_string())?;
        Ok(())
    }
    pub fn remove_monitor(&self, id: &str) -> DbResult<()> {
        self.connection
            .execute("DELETE FROM saved_searches WHERE id=?1", [id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn remove(&self, id: &str) -> DbResult<()> {
        self.connection
            .execute("DELETE FROM publications WHERE id=?1", [id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn cache_get(&self, key: &str) -> DbResult<Option<SearchResult>> {
        let payload: Option<String> = self
            .connection
            .query_row(
                "SELECT payload FROM provider_cache WHERE cache_key=?1 AND expires_at>unixepoch()",
                [key],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        payload
            .map(|s| {
                serde_json::from_str::<SearchResult>(&s)
                    .map(|mut r| {
                        r.cached = true;
                        r
                    })
                    .map_err(|e| e.to_string())
            })
            .transpose()
    }
    pub fn cache_put(&self, key: &str, result: &SearchResult) -> DbResult<()> {
        self.connection
            .execute(
                "DELETE FROM provider_cache WHERE expires_at<=unixepoch()",
                [],
            )
            .map_err(|e| e.to_string())?;
        self.connection
            .execute(
                "INSERT OR REPLACE INTO provider_cache VALUES(?1,?2,unixepoch()+3600)",
                params![
                    key,
                    serde_json::to_string(result).map_err(|e| e.to_string())?
                ],
            )
            .map_err(|e| e.to_string())?;
        self.connection.execute("DELETE FROM provider_cache WHERE cache_key IN (SELECT cache_key FROM (SELECT cache_key, row_number() OVER (ORDER BY expires_at DESC,rowid DESC) AS n, sum(length(CAST(payload AS BLOB))) OVER (ORDER BY expires_at DESC,rowid DESC) AS bytes FROM provider_cache) WHERE n>50 OR bytes>67108864)",[]).map_err(|e|e.to_string())?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Publication {
        crate::providers::openalex::normalize(
            &serde_json::from_str(include_str!("../../../tests/fixtures/openalex.json")).unwrap(),
            "2026-11-25T00:00:00Z",
        )
        .unwrap()
    }
    #[test]
    fn timeline_aggregates_beyond_first_page_and_filters_before_pagination() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Database::open(&dir.path().join("timeline.db")).unwrap();
        for index in 0..30 {
            let mut paper = fixture();
            paper.provider_id = format!("https://openalex.org/W{}", index + 1);
            paper.doi = None;
            paper.year = if index < 27 { Some(2020) } else { None };
            db.save(paper).unwrap();
        }
        let first = db.timeline(None, 1).unwrap();
        assert_eq!(first.total, 30);
        assert_eq!(first.publications.len(), 25);
        assert_eq!(
            first
                .years
                .iter()
                .find(|y| y.year == Some(2020))
                .unwrap()
                .count,
            27
        );
        let second = db.timeline(Some(2020), 2).unwrap();
        assert_eq!(second.total, 27);
        assert_eq!(second.publications.len(), 2);
        assert!(second.publications.iter().all(|p| p.year == Some(2020)));
        assert_eq!(db.timeline(Some(1999), 1).unwrap().total, 0);
        assert!(db.timeline(None, 0).is_err());
    }
    #[test]
    fn persistence_deduplication_fts_and_deletion() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.db");
        let mut db = Database::open(&path).unwrap();
        let id = db.save(fixture()).unwrap();
        assert_eq!(id, db.save(fixture()).unwrap());
        let mut duplicate = fixture();
        duplicate.provider_id = "https://openalex.org/W456".into();
        assert_eq!(id, db.save(duplicate).unwrap());
        assert_eq!(db.list("", 1).unwrap().total, 1);
        assert_eq!(db.list("abstract", 1).unwrap().total, 1);
        assert_eq!(db.list("\" OR *", 1).unwrap().total, 0);
        drop(db);
        let db = Database::open(&path).unwrap();
        assert_eq!(db.list("", 1).unwrap().publications[0].citations, None);
        db.remove(&id).unwrap();
        assert_eq!(db.list("abstract", 1).unwrap().total, 0);
    }

    #[test]
    fn version_three_migration_and_citation_cache_preserve_observations() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("legacy.db");
        let mut db = Database::open(&path).unwrap();
        let id = db.save(fixture()).unwrap();
        db.connection
            .execute_batch("DROP TABLE citation_cache; PRAGMA user_version=3;")
            .unwrap();
        drop(db);
        let db = Database::open(&path).unwrap();
        assert_eq!(db.list("", 1).unwrap().publications[0].id, id);
        db.citation_seed("work", "original-time", 86400).unwrap();
        db.citation_seed("work", "later-time", 86400).unwrap();
        assert_eq!(
            db.citation_get("work").unwrap().as_deref(),
            Some("original-time")
        );
        db.connection
            .execute("UPDATE citation_cache SET expires_at=0", [])
            .unwrap();
        db.citation_seed("work", "later-time", 86400).unwrap();
        assert_eq!(
            db.citation_get("work").unwrap().as_deref(),
            Some("later-time")
        );
    }
    #[test]
    fn cache_and_future_schema() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.db");
        let db = Database::open(&path).unwrap();
        let result = SearchResult {
            next_cursor: None,
            snapshot_id: None,
            count_kind: crate::domain::CountKind::Estimated,
            provider_total: None,
            statuses: vec![],
            publications: vec![fixture()],
            total: 1,
            page: 1,
            per_page: 25,
            cached: false,
        };
        db.cache_put("q", &result).unwrap();
        assert!(db.cache_get("q").unwrap().unwrap().cached);
        db.connection
            .execute("UPDATE provider_cache SET expires_at=0", [])
            .unwrap();
        assert!(db.cache_get("q").unwrap().is_none());
        db.connection
            .execute_batch("PRAGMA user_version=99;")
            .unwrap();
        drop(db);
        assert!(Database::open(&path).is_err());
    }
}

#[cfg(test)]
mod monitor_tests {
    use super::*;
    #[test]
    fn migrates_v1_and_persists_saved_search_baselines() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.db");
        let connection = Connection::open(&path).unwrap();
        connection
            .execute_batch(include_str!("../../migrations/001_initial.sql"))
            .unwrap();
        drop(connection);
        let query=serde_json::from_str(r#"{"text":"forest","page":1,"per_page":25,"year_from":null,"year_to":null,"min_citations":null,"max_citations":null,"open_access":false,"sort":"date"}"#).unwrap();
        let monitor = crate::domain::Monitor {
            id: uuid::Uuid::new_v4().to_string(),
            query,
            seen: vec!["10.1234/test".into()],
            checked_at: Some("2026-11-25T00:00:00Z".into()),
        };
        let db = Database::open(&path).unwrap();
        db.save_monitor(&monitor).unwrap();
        drop(db);
        let db = Database::open(&path).unwrap();
        let saved = db.list_monitors().unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].seen, monitor.seen);
        assert_eq!(saved[0].query.providers, vec!["OpenAlex"]);
        db.remove_monitor(&monitor.id).unwrap();
        assert!(db.list_monitors().unwrap().is_empty());
    }
}
