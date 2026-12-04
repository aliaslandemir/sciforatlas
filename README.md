# sciforatlas

A desktop application for searching scientific literature, exploring citation networks and keeping a local research library.

## Features

- Search publications across databases with filters, deduplication and source provenance.
- Explore references and citing papers in chronological timelines and interactive networks.
- Compare paper wording and TF-IDF similarity; inspect citation communities and available field-normalized metrics.
- Save titles, metadata and abstracts for offline search. Export BibTeX, RIS, CSV, JSON and citation GraphML.
- Analyze local PDF and Markdown folders in Literature Analysis: Documents, Article Analysis and Collection Analysis.
- Convert text PDFs locally with pdf-inspector; retain source passages, compute text statistics and TF-IDF, inspect duplicates, and export JSON/CSV and SVG figures.
- Light and dark themes, adjustable text size and optional API keys stored in the operating system credential store.

## Screenshot

![Discover page in the sciforatlas desktop app](docs/screenshots/discover.png)

## Installation and development

Version 0.1.0 is being prepared for its first publication. No tested, signed installers are available yet; build from source.

Install Node.js 22.12 or newer, npm and stable Rust. Follow the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/) for Windows, macOS or Linux. Windows requires Microsoft C++ Build Tools and WebView2; macOS requires Xcode command-line tools.

On Ubuntu 24.04, install the native dependencies:

```sh
sudo apt update
sudo apt install libdbus-1-dev libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libayatana-appindicator3-dev librsvg2-dev patchelf
```

From the cloned repository:

```sh
npm ci
npm run desktop
```

Use `npm run desktop:build` to build for the current operating system. `npm run dev` provides a browser preview; database access and local storage require the desktop app. For WSL graphics issues, `npm run desktop:wsl` enables software rendering. See [development and checks](docs/DEVELOPMENT.md).

## Local literature workflow

1. Open **Literature Analysis → Documents** and select an input folder through the native dialog.
2. Optionally include subfolders. Enable PDF conversion and choose an output folder, or analyze existing Markdown directly.
3. Set custom stopwords and optional semicolon-separated section headings, then **Scan and analyze**. Progress, individual errors and cancellation are available.
4. Inspect extracted passages and statistics in **Article Analysis**; export the complete article as JSON or CSV.
5. Explore **Collection Analysis**, switch raw/document/normalized/TF-IDF frequencies, filter terms, adjust top N and export figures as SVG or their underlying data as CSV.

All computation is local Rust. No Python, OCR service, model, GPU or upload is required. Existing outputs are never overwritten; content hashes skip unchanged conversions and analysis. The last analysis survives restart. Limits are 1,000 documents / 256 MiB per run, 32 MiB per file and two workers. Similarity matrices retain the first 100 unique articles (sorted by source path); charts display at most 30 matrix rows. Terms/phrases retain the top 1,000 by normalized frequency. Cancellation waits for an active parser call and returns completed partial results. See [verification and benchmark evidence](docs/STATUS.md).

## Scientific databases

| Database   | Use                                                                            |
| ---------- | ------------------------------------------------------------------------------ |
| OpenAlex   | Publications, citation relationships and available normalized citation metrics |
| Crossref   | Publication metadata and DOI searches                                          |
| Europe PMC | Biomedical and life-science publications                                       |

Search terms go to the selected databases; citation exploration sends OpenAlex work identifiers. Saved metadata stays on your device. No telemetry or AI uploads. API keys are optional and activated explicitly each session. See [provider behavior](docs/API_PROVIDERS.md) and [storage and backup](docs/DATA_MODEL.md).

## Technology stack

Rust, Tauri 2, React, TypeScript, Vite and embedded SQLite with FTS5. Cytoscape renders networks; Plotly renders the library timeline. No database server or dedicated GPU is required.

## Current limitations

- Searches retrieve at most 300 records per publication database. Large or partially failed searches are incomplete; provider totals may overlap. Crossref does not support this application's Boolean, exact-phrase, open-access or citation filters.
- Citation networks are sampled and limited to 500 papers, 2,000 edges and four hops. Rankings and clusters describe that sample. Text similarity does not establish scientific agreement.
- Literature analysis uses deterministic extraction. Titles, authors, publication years and own DOIs are extracted from front matter, citation lines and usable embedded PDF metadata; missing information remains unavailable. Results/conclusion passages are not generated interpretations. Dataset links in articles remain available.
- PDF conversion has no OCR: unreadable PDFs are reported as errors; partly readable PDFs retain their text with page/encoding warnings. No PDF downloading, AI generation, payments or cloud synchronization.
- Linux/WSL verification is documented; Windows/macOS runtime acceptance, signing and installers remain unverified. See [current verification status](docs/STATUS.md).

## Licence

The repository currently contains the [MIT licence](LICENSE). The owner must review its licence choice and copyright attribution before public publication; the licence has not been changed. Third-party notices and outstanding packaging reviews are documented in [dependency licences](docs/THIRD_PARTY.md).
