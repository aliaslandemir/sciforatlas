# Development

Use Node.js 22.12+ and stable Rust with rustfmt and Clippy. Install the platform dependencies linked in README.md, then run `npm ci`. Keep both dependency lockfiles.

## Checks

```sh
npm run build
npm run lint
npm test
npm run format:check
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo test --manifest-path src-tauri/Cargo.toml --features desktop --locked
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --locked -- -D warnings
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --features desktop --locked -- -D warnings
npm run tauri -- build --no-bundle
```

The CI matrix configures Linux, Windows and macOS checks; configuration is not evidence of successful runs. The manual installer workflow uploads unsigned artifacts without publishing a release.

## Live and native acceptance

These opt-in checks use actual provider APIs and temporary SQLite databases. They can consume provider quotas. Unit tests use fixtures and do not require network access.

```sh
cargo run --manifest-path src-tauri/Cargo.toml --example search_acceptance --locked
cargo run --manifest-path src-tauri/Cargo.toml --example citation_acceptance --locked
```

For native citation acceptance, start `npm run dev`, then run `cargo run --manifest-path src-tauri/Cargo.toml --features desktop --example native_citation_acceptance --locked` in another terminal. It exercises the real webview and backend using isolated storage; close its window after inspection. On WSL, prefix the Cargo command with `GDK_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1` if needed. This automated DOM workflow does not replace manual keyboard, save-dialog or platform acceptance.

Architecture, migrations and provider contracts are documented in ARCHITECTURE.md, DATA_MODEL.md and API_PROVIDERS.md. STATUS.md is the single current verification record. The current specification is retained in SPECIFICATION.md. Release packaging, platform acceptance and remaining limitations are tracked in STATUS.md; distribution requirements are in THIRD_PARTY.md.

## Offline literature validation

`cargo run --manifest-path src-tauri/Cargo.toml --example literature_benchmark` exercises fresh/warm 10, 100 and 1,000-document collections. Pass a folder argument to benchmark PDFs. Inputs are read-only; the example writes outputs/database into a temporary directory. For peak memory, build first and invoke the executable with `/usr/bin/time -v`.

With Vite running and a Linux display available, `cargo run --manifest-path src-tauri/Cargo.toml --example native_literature_acceptance --features desktop` uses an isolated fixture/database and checks the actual desktop views offline. It does not interact with user documents or credentials. This complements Rust/frontend checks; native folder/save dialogs and platform acceptance still need manual validation.

## Repository layout and cleanup

- `src/`: React views, components, services and colocated frontend tests.
- `src-tauri/src/`: Rust domain, providers, storage, commands and literature modules.
- `src-tauri/tests/fixtures/`: all Rust test fixtures; `src-tauri/examples/`: focused acceptance and literature diagnostic tools.
- `docs/`: specification, architecture, storage/provider contracts, development, verification and third-party notices. STATUS.md also holds remaining acceptance work; there is no separate release-preparation or roadmap report.
- `scripts/`: dependency-notice generation and generated-file cleanup.

Run `npm run clean -- --dry-run` to preview, then `npm run clean` to remove generated frontend output, TypeScript/Vite caches, generated Tauri schemas and Rust compiler artifacts. Stop development servers/builds first. Cleanup retains `src-tauri/target/release/sciforatlas` (or `.exe`), any release installers, installed npm dependencies, source files, lockfiles and local documents. A later build recreates its artifacts and will take longer after cleanup. The desktop Rust library builds only its required Rust library format, avoiding unused static/shared library outputs.

The `src-tauri/analysethis/` folder contains local user documents and is excluded from Git/formatting. Cleanup does not modify it. Keep databases and credentials out of source control. The cleanup script deliberately has no arbitrary-path deletion option.

## Before the first public push

Run the checks above, inspect `git diff --check` and `git status --short`, and review the staged diff. Keep STATUS.md honest about checks that could not run. Run `npm audit` and, with cargo-audit installed, `cargo audit --file src-tauri/Cargo.lock`; these need advisory-network access. Review the existing MIT attribution before publication and THIRD_PARTY.md before distributing binaries.

The README screenshots show the native Linux app with `src-tauri/tests/fixtures/article.md`, processed by the real Rust analysis pipeline in temporary storage. The article is synthetic test data. Refresh captures when the interface changes; do not put private paper contents or credentials in screenshots.

Suggested GitHub description: “Desktop scientific literature search, citation exploration and local PDF/Markdown analysis. Built with Rust and Tauri.” Suggested topics: `rust`, `tauri`, `literature-search`, `research-tools`, `openalex`, `sqlite`, `bibliometrics`.
