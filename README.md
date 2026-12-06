# sciforatlas

Search scientific literature, follow citations, and work through a folder of papers on your own machine.

**v0.1.0 · developer preview.** Build from source. Linux/WSL has been exercised; Windows and macOS runtime checks are still pending. There are no tested, signed installers yet.

## A folder of papers, a closer look

Literature Analysis works with local PDFs and Markdown. It converts text PDFs, extracts article metadata and source passages, and compares the collection through term frequencies, TF-IDF, co-occurrence and wording similarity. Nothing is uploaded.

![Collection Analysis with frequency controls and charts](docs/screenshots/collection-analysis.png)

The running Linux desktop app, using the repository's synthetic test article. These figures demonstrate the interface, not research results.

<details>
<summary>Article details and document setup</summary>

![Article Analysis showing extracted metadata and keywords](docs/screenshots/article-analysis.png)

![Documents view with folder selection and analysis options](docs/screenshots/documents.png)

</details>

1. Open **Literature Analysis → Documents** and choose an input folder.
2. For PDFs, enable conversion and choose an output folder. Existing Markdown can be analyzed directly.
3. Run **Scan and analyze**, then open **Article Analysis** or **Collection Analysis**.
4. Export article/collection data as JSON or CSV, and figures as SVG.

Originals and existing outputs are preserved. Unchanged files use cached results; the last report survives restart. No Python, model, OCR service or GPU is needed.

## Search, citations, library

- Search **OpenAlex, Crossref and Europe PMC**, with filters, deduplication and source timestamps.
- Follow references and citing papers in a chronological view or interactive network. Inspect citation communities and available normalized metrics.
- Save metadata and abstracts to a local SQLite library, search it offline, and explore its timeline.
- Export BibTeX, RIS, CSV, JSON and citation GraphML.

Search terms go to the selected providers; citation exploration sends OpenAlex work identifiers. Local document analysis stays offline. There is no telemetry or automatic AI upload. Optional API credentials use the operating system's secure store and must be activated each session. [Provider details](docs/API_PROVIDERS.md) · [Storage and backup](docs/DATA_MODEL.md)

## Run it

Install Node.js 22.12+, npm, stable Rust and the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/). Windows needs Microsoft C++ Build Tools and WebView2; macOS needs Xcode command-line tools.

On Ubuntu 24.04:

```sh
sudo apt update
sudo apt install libdbus-1-dev libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libayatana-appindicator3-dev librsvg2-dev patchelf
```

From the repository root:

```sh
npm ci
npm run desktop
```

`npm run desktop:build` builds for your operating system. For WSL graphics problems, try `npm run desktop:wsl`. `npm run dev` is a browser preview; native folders, analysis and database access need the desktop app.

On Linux, optional API-key storage also needs an unlocked Secret Service provider (for example, GNOME Keyring). If none is running, key storage fails visibly; anonymous search and local analysis remain available.

The stack is Rust, Tauri 2, React, TypeScript, Vite and embedded SQLite/FTS5. Cytoscape draws citation networks; Plotly draws the library timeline. [Development and checks](docs/DEVELOPMENT.md)

## Rough edges

PDF extraction is imperfect. Process only PDFs you trust: compressed content can exhaust memory, and cancellation cannot interrupt an active parser call. There is no OCR; scanned files may fail, and partly readable files carry warnings. Tables, equations and columns need checking against the original. Extracted findings are source passages, not generated conclusions. Similarity measures wording, not scientific agreement.

Local runs accept up to 1,000 files / 256 MiB, with a 32 MiB limit per file. Cancellation waits for the active parser call. Similarity matrices store up to 100 articles and display up to 30; section recognition and stopwords are mainly English.

Provider searches retrieve at most 300 records per database. Citation graphs are samples, capped at 500 papers, 2,000 edges and four hops. Crossref cannot enforce this app's Boolean, exact-phrase, open-access or citation filters. Missing metrics remain unavailable.

Native folder/save dialogs, credential activation, Windows/macOS runtime behavior and installer packaging still need acceptance checks. See [verification, benchmarks and remaining limits](docs/STATUS.md).

## Contributing and licence

Small fixes, reproducible bug reports and extraction examples are useful. Start with [CONTRIBUTING.md](CONTRIBUTING.md); changes are listed in the [changelog](CHANGELOG.md).

[MIT](LICENSE), copyright 2026 sciforatlas contributors. Dependency notices and outstanding binary-distribution reviews are in [THIRD_PARTY.md](docs/THIRD_PARTY.md).
