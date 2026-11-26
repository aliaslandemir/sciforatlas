# Verification status

Updated 2026-11-26 for **sciforatlas v0.1.0**. This is the single status record. The application is being prepared for publication; nothing has been pushed or released.

## Implemented scope

- Discover: OpenAlex, Crossref and Europe PMC; filters, Boolean queries where supported, cross-provider deduplication, metadata reconciliation, stable snapshot pagination, explicit count classifications and source observations.
- Citation Map: OpenAlex references/citing papers, configurable multi-hop traversal, cached incremental expansion, chronological cards and interactive networks, PageRank foundational candidates, citation communities, text topics, TF-IDF/cosine similarity, separate title/abstract word overlap and available provider-normalized citation metrics.
- Library and Timeline: SQLite persistence, offline metadata/abstract search, publication-year summaries, selected-paper BibTeX/RIS/CSV/JSON exports and graph JSON/GraphML exports.
- Evidence Search: local matching against saved or selected titles and abstracts, with source excerpts. No generated answers or uploads.
- Datasets: separate DataCite and Zenodo searches with provider metadata, licences and relationship identifiers; repository links only.
- Monitoring: persisted saved searches and manual checks against the newest result page.
- Settings: light/dark themes, text size and optional OpenAlex/Crossref credentials in the operating system store, explicitly activated per session.

## Verification

| Check                   | Evidence                                                                                                                                                                                                                                |
| ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Frontend                | 31 tests pass; TypeScript/Vite production build, ESLint and formatting checked                                                                                                                                                          |
| Rust                    | 32 tests pass in both core and desktop configurations; formatting and Clippy across all targets checked                                                                                                                                 |
| Migration compatibility | Versions 1 and 3 upgrade through migration 004 without losing saved records; future schema versions rejected; cache restart/provenance regressions pass                                                                                 |
| Clean source copy       | Locked npm installation, frontend build/tests and Rust core tests pass in a fresh temporary directory using installed toolchains and cached dependencies; no project build outputs or local databases copied                            |
| Linux production build  | Tauri optimized executable builds with `--no-bundle`; no installer, signing or release publication claimed                                                                                                                              |
| Version consistency     | npm manifest/lock, Cargo manifest/lock and Tauri configuration agree on 0.1.0; HTTP user agent derives from Cargo version                                                                                                               |
| Native workflow         | Actual Tauri/WebKit DOM automation verifies discovery, save, library, selected Evidence Search, library timeline, saved-search persistence, dataset/settings navigation and theme toggle; citation expansion checks are described below |
| CI                      | Linux, Windows and macOS matrices configured; desktop tests included. Remote CI has not run                                                                                                                                             |

The clean npm install initially hit sandbox `EPERM` when validating esbuild; authorized execution succeeded. Network and native-window checks require authorized access in this environment. The existing lazy Plotly chunk-size advisory remains (approximately 1.22 MB minified); it is separate from initial loading.

## Scientific verification evidence

Live provider checks use actual APIs, never fixture fallback. Unit fixtures remain test-only.

- Search acceptance: 894–895 unique papers from 900 retrieved records across three databases; stable disjoint pages and unchanged cached back navigation. A filtered Boolean search returned 567 papers satisfying date/OA/citation filters from OpenAlex and Europe PMC; Crossref explicitly rejected unsupported syntax. Counts correctly remained incomplete.
- Citation acceptance rerun after release cleanup: 80 papers/81 edges from six attempts and two cache hits, including 78 papers with normalized metrics; incremental expansion reached 120 papers/122 edges with three more attempts and two cache hits. A reopened temporary database replayed the first-hop graph with three cache hits, no network requests and unchanged observation timestamps.
- Native citation acceptance previously verified 60 → 100 papers, stable assessed paper, year filtering, worker analysis, chronological canvas and SQLite save in the real desktop webview. The retained acceptance example also exercises the renamed Evidence Search workflow.
- A recorded synthetic 500-paper/2,000-edge analysis took approximately 287 ms. This is not a whole-app memory/startup benchmark or a performance guarantee.

## Resource and interpretation limits

Search retrieves at most 300 records per publication provider. Provider totals may overlap; a ranked snapshot lasts one hour. Search cache retention is 50 entries/64 MiB of payloads. Large, filtered-out or failed-provider searches remain incomplete, not systematic-review exports. Provider matching and coverage differ.

Citation exploration supports depth 1–4, 2–500 papers, 1–2,000 edges and 1–30 actual HTTP attempts per operation; retries consume the same budget. Each visited paper processes one 20-record page per direction per operation. Graph metadata is capped at 8 MiB. Citation observations last 24 hours and graph sessions one hour, bounded together to 512 entries/32 MiB of payloads. Sessions require a retained token; automatic UI restoration after restart is not implemented. Discovery/citation cancellation drops network/gate/retry futures; already-dispatched SQLite work can finish. Dataset cancellation only suppresses late results.

PageRank and foundational candidates describe the acquired sample. Communities use greedy modularity; text topics use bounded spherical k-means. TF-IDF/cosine measures weighted wording, not synonyms or scientific agreement. Missing text and metrics remain unavailable. OpenAlex FWCI and percentiles retain provider provenance and normalize by publication type, year and primary subfield; recent citation windows may be incomplete. Timeline lane spacing is not elapsed time.

## Outstanding publication and platform work

- Owner review of the existing MIT licence and copyright attribution is required before public publication. The licence is unchanged. Third-party inventory/notice gaps and platform distribution obligations are documented in THIRD_PARTY.md.
- Windows/macOS builds, runtime acceptance, signing and installers are unverified. Workflow configuration is not evidence of platform compatibility.
- Native export-dialog interaction, opening exports in reference managers, external links and full keyboard/accessibility acceptance remain pending. Automated DOM interaction does not replace these checks.
- No running Linux Secret Service was available in the earlier vault check. Real key activation/unlock/persistence, authenticated requests and Windows/macOS credential stores remain unaccepted. No user secrets were read or created during verification.
- Dataset improvement work remains deferred. Manual monitoring only checks the newest page against up to 1,000 stored identifiers. Evidence Search returns at most the first 25 library matches.
- PDF downloading/processing, AI generation, payments and cloud synchronization are excluded. No release, tag, commit or push has been created by release preparation.
