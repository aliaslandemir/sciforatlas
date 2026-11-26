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
cargo run --manifest-path src-tauri/Cargo.toml --example research_smoke --locked
```

For native citation acceptance, start `npm run dev`, then run `cargo run --manifest-path src-tauri/Cargo.toml --features desktop --example native_citation_acceptance --locked` in another terminal. It exercises the real webview and backend using isolated storage; close its window after inspection. On WSL, prefix the Cargo command with `GDK_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1` if needed. This automated DOM workflow does not replace manual keyboard, save-dialog or platform acceptance.

Architecture, migrations and provider contracts are documented in ARCHITECTURE.md, DATA_MODEL.md and API_PROVIDERS.md. STATUS.md is the single current verification record. The original scope is retained in SPECIFICATION.md; excluded PDF, AI, payment and cloud work is not part of v0.1.0.
