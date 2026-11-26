# v0.1.0 publication preparation

Prepared 2026-11-26. No commit, tag, push or public release was created. The MIT licence remains unchanged.

## Cleanup

- Renamed Ask to Evidence Search, including navigation, selection actions, component and regression-test labels.
- Removed the unreachable planned-feature screen and unused styles, duplicate OpenAlex string helper, unreachable credential branch and unused reqwest JSON feature. Retained security checks, provenance, tests and opt-in live/native acceptance examples.
- Extracted citation session orchestration from a dense macro body for normal Rust formatting; formatted desktop command registration; derived the HTTP user agent from the package version.
- Simplified user-facing text, exposed database choices, prevented deselecting the last database, clarified Crossref limitations, added evidence/timeline loading text, removed the empty timeline chart area and made chart labels follow the active theme. Detailed similarity methodology remains available in an expandable section.
- Removed benchmark console output from tests; retained sanitized operational warnings for worker fallback/cancellation failures. No provider data or credentials are logged by those warnings.
- Rewrote README and CHANGELOG, consolidated status into docs/STATUS.md, replaced historical development narration with a current roadmap, and removed the personal workspace path from AGENTS.md.
- Added a real desktop screenshot, development instructions, a reproducible dependency-licence inventory and collected notice texts. No new runtime dependency was added.
- Expanded ignore rules for databases, build outputs, caches, logs, credentials and local editor files. Both lockfiles remain present.
- Added desktop-feature tests to the three-platform CI matrix. Installer generation remains manual and unpublished. Vite ignores Rust target output to avoid reloads during native compilation.

## Verification and remaining limits

31 frontend tests and 32 Rust tests in both configurations pass. TypeScript/Vite production builds, ESLint, Prettier, Rust formatting and core/desktop all-target Clippy pass. Tauri builds an optimized Linux executable with `--no-bundle`. Version 0.1.0 is consistent across manifests and lockfiles.

A source-only temporary copy successfully ran `npm ci --offline`, frontend build/tests and Rust core tests with a fresh target directory. It used existing toolchains and local dependency caches; this does not claim a clean operating-system installation. The sandbox blocked esbuild process validation until authorized execution. No dependency lockfile update was needed.

Native Tauri DOM automation passed discovery, save, library, selected Evidence Search, library timeline, saved-search persistence, dataset/settings navigation and theme toggling. Live citation expansion/cache acceptance was rerun successfully after the Rust refactor: 80 → 120 papers, followed by cache replay after restart with no network requests and preserved timestamps. Earlier complete native citation acceptance remains recorded in STATUS.md. The current extended native run reported its core-page checks before the window closed; it is not counted as a new complete native citation pass. Manual export dialogs, complete accessibility and Windows/macOS acceptance remain pending. The large lazy Plotly chunk remains a build advisory.

The dependency inventory contains 875 packages and 409 distinct notice texts. 107 entries have no standalone installed notice file, including absent optional platform binaries and source archives that omit them. THIRD_PARTY.md records this unresolved binary-distribution review, MPL source availability and native-system component obligations. **Owner review of MIT and its copyright attribution is still required before public publication.**

## Repository and sensitive-data review

The main branch has no commits, no tracked files and no remote. All publication files therefore appear untracked rather than as an ordinary commit diff. Source/configuration changes were compared against the local pre-cleanup tool snapshot. Both lockfiles were retained unchanged.

The publishable files were scanned for common access-token/private-key signatures, credential assignments and personal workspace paths; no matches were found. Test credentials are synthetic. The repository has no commit history. Internal `refs/codex` tree snapshots retain the former workspace path in old AGENTS.md copies; they were inspected but not rewritten. They are not part of the proposed `main` push. Do not use `--mirror` or `--all`. This scan is not a guarantee against every possible secret format.

Ignored dependency folders, targets, generated schemas, frontend output and compiler caches were excluded from the clean-copy check and publication file list. No local database, environment file, private key, log or temporary script is included.

## Changed files

Removed: root STATUS.md. Renamed: src/features/Ask.tsx → src/features/EvidenceSearch.tsx.

Modified:

- .github/workflows/ci.yml, .gitignore, AGENTS.md, CHANGELOG.md, README.md, eslint.config.js, vite.config.ts.
- docs/API_PROVIDERS.md, docs/DATA_MODEL.md, docs/DEVELOPMENT_PLAN.md, docs/STATUS.md.
- src-tauri/Cargo.toml; src-tauri/src/application.rs, credentials.rs, lib.rs, providers/http.rs, providers/openalex.rs; src-tauri/examples/native_citation_acceptance.js.
- src/App.tsx, src/App.test.tsx, src/styles.css; src/features/CitationInsights.tsx, CitationMap.tsx, Datasets.tsx, KeywordBuilder.tsx, Monitoring.tsx, Timeline.tsx; src/services/api.ts, intelligence.test.ts.

Added: docs/DEVELOPMENT.md, docs/THIRD_PARTY.md, docs/DEPENDENCY_LICENSES.json, docs/THIRD_PARTY_NOTICES.txt, docs/screenshots/discover.png, this report and scripts/third-party-notices.mjs.

## Suggested initial commit and push

Suggested message: `Prepare sciforatlas v0.1.0 for initial publication`.

After owner approval and creation of an empty GitHub repository, run from the repository root. Enter its SSH or HTTPS Git URL when prompted. Review staged files before committing; these commands do not create a release or tag.

```sh
git status --short
git add .
git diff --cached --check
git diff --cached --stat
git diff --cached
git commit -m "Prepare sciforatlas v0.1.0 for initial publication"
read -r -p "GitHub repository URL: " sciforatlas_remote_url
git remote add origin "$sciforatlas_remote_url"
git remote -v
git push -u origin main
```

The commands assume the observed initial state: branch main and no existing origin. Run the configured CI on GitHub before treating Windows/macOS builds or installers as verified.
