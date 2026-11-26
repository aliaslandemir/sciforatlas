# Provider integration

Official documentation consulted on 2026-11-25 and revisited for Priority 1 on 2026-11-26:

- OpenAlex: https://help.openalex.org/api/searching/ and https://help.openalex.org/data/works/attributes/
- Crossref: https://www.crossref.org/documentation/retrieve-metadata/rest-api and https://api.crossref.org/swagger-ui/index.html
- Europe PMC: https://www.ebi.ac.uk/europepmc/webservices/rest and https://dev.europepmc.org/docs/EBI_Europe_PMC_Web_Service_Reference.pdf
- DataCite: https://support.datacite.org/docs/api-queries
- Zenodo: https://developers.zenodo.org/
- OpenAlex authentication: https://help.openalex.org/api/authentication/
- Crossref authentication/rate limits: https://www.crossref.org/documentation/retrieve-metadata/rest-api/access-and-authentication
- OS credential-store binding: https://docs.rs/keyring/3.6.3/keyring/
- Native save dialogs: https://v2.tauri.app/plugin/dialog/

## Literature

OpenAlex uses `GET https://api.openalex.org/works`, encoded search/filter/sort/page parameters, quoted DOI filters, inclusive year/citation bounds and provenance timestamps. References retrieve a work and page its `referenced_works` in batches of 20 through an OpenAlex-ID filter. Incoming citations use `filter=cites:W…`, 20 records per page, citation-count ordering. Configurable breadth-first traversal and incremental offsets remain constrained by depth, node, edge and actual-attempt budgets; retries count and cache hits do not. Caller URLs and arbitrary filters are not accepted by citation commands.

Crossref uses `GET https://api.crossref.org/works`, `query.bibliographic`, DOI/date filters, rows/offset and explicit date/citation sorting. Bibliographic query ranking is not Boolean filtering. Unsupported Boolean/exact-phrase, OA and citation-range queries produce a visible provider failure before network access. Absence of an OA field is preserved as null; a license entry is not interpreted as proof of open access.

Europe PMC uses `GET https://www.ebi.ac.uk/europepmc/webservices/rest/search`, JSON core results, cursorMark/pageSize, DOI or keyword expressions, `FIRST_PDATE`, `CITED`, `OPEN_ACCESS` and provider sort syntax. Core metadata is normalized separately from Crossref and OpenAlex.

The unified adapter collects at most 300 records per provider using three sequential 100-row pages, merges DOI/provider-ID matches across the retrieved set, retains source fields/timestamps and ranks before snapshot pagination. Provider totals are estimated combined matches; unique totals are exact only within a completed bounded retrieval. Truncation, post-reconciliation filtering and failed providers produce incomplete status. SQLite caches successful snapshots for one hour; partial snapshots support continuation only and are not reused on fresh searches. Refresh bypasses query-cache reuse.

OpenAlex and Europe PMC receive the same validated parenthesized Boolean expression (AND/OR/NOT, words and quoted phrases). Their indexed content and text normalization still differ; identical syntax does not imply identical recall. Plain Crossref keywords remain bibliographic ranking. Numerical/OA filters are rechecked on reconciled metadata.

Settings optionally activate OpenAlex Authorization Bearer and Crossref crossref-api-key Bearer credentials from native OS stores. Keys never enter URLs, persistence outside the vault, logs or API responses to the frontend. Startup is anonymous until activation; existing cached results remain unchanged until refreshed. Account quotas/charges may apply to requests and retries.

## Datasets

DataCite searches `GET https://api.datacite.org/dois` with query, resource-type-id=dataset and page parameters. Zenodo searches `GET https://zenodo.org/api/records` with a dataset resource-type constraint. License, formats, sizes and explicit related identifiers are optional and remain unknown when missing. Relationships are displayed with the provider's relation type; no relationship is inferred from matching words.

Repository links allow users to inspect external download options. The app does not yet perform managed dataset downloads or claim authorization from a missing license. Search text/filters are transmitted only to the selected provider. Citation exploration transmits OpenAlex identifiers. Evidence Search never uploads local content.

## Bounds and testing

All adapters use allowlisted HTTPS endpoints, disabled redirects, 30-second per-attempt timeouts and 12 MiB streamed response limits. Host gates serialize requests and space starts by one second, including Crossref public-pool requirements. At most two retries cover connection/timeout, 429, 500/502/503/504; Retry-After is honored for short retries, and long numeric cooldowns persist across calls (up to 24 hours). Each request including waits has a 95-second deadline. Four graph/dataset requests and eight literature jobs are the desktop admission limits. Snapshot acquisition permits at most nine operations before retries, with an 8 MiB final publication-payload cap. Cache payloads are bounded at 64 MiB/50 entries.

Tests use explicitly synthetic records only inside test modules and `tests/fixtures`. `examples/research_smoke.rs` verifies actual provider responses, and its successful run is recorded in STATUS.md. Semantic Scholar, Unpaywall and Dataverse remain planned. Native credential persistence and authenticated live requests remain to be accepted on supported OSes.

## Citation metrics and provenance

OpenAlex supplies FWCI, citation-normalized percentile and primary topic/subfield when available. The adapter accepts only finite nonnegative FWCI and percentiles in [0,1], preserves zero, and leaves absent data unavailable. Provider normalization uses publication type, year and primary subfield, with the publication year plus three following years; incomplete recent windows are disclosed. These metrics are distinct from local PageRank and lexical similarity. Original cache retrieval times survive reuse.

Official contracts consulted: [work attributes](https://help.openalex.org/data/works/attributes/), [citations](https://help.openalex.org/data/works/citations/), [topics](https://help.openalex.org/data/topics/) and [paging](https://help.openalex.org/api/paging/). Live response verification is recorded in STATUS.md and reproducible with the citation_acceptance example.
