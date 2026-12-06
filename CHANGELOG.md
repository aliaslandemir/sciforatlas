# Changelog

## 0.1.0 — Unreleased

- Publication search through OpenAlex, Crossref and Europe PMC, with bounded deduplication, filters, stable pagination and provenance.
- Local SQLite library and bibliography exports.
- Configurable citation exploration, cached incremental networks, chronological maps, PageRank, communities and text similarity.
- Offline Literature Analysis: local PDF-to-Markdown conversion, article extraction, text and collection statistics, interactive SVG figures and JSON/CSV exports.
- Removed standalone dataset discovery, evidence search and monitoring; preserved existing saved-search data as an archive.
- Light/dark themes, text-size controls and optional OS-stored API credentials.
- Patched bundled SQLite via rusqlite 0.41.1, retained checked nonnegative row counts, and replaced two yanked Rust dependency versions.
- Developer-preview documentation and native literature screenshots; compatible security fixes for cross-spawn and minimatch in the development toolchain.

Platform verification and release limitations are recorded in [STATUS.md](docs/STATUS.md).
