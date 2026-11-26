# sciforatlas engineering instructions

The product and repository are named **sciforatlas**. Work from the repository root.

The user specification is preserved in docs/SPECIFICATION.md. It governs implementation. Follow its phases sequentially and prioritize a working end-to-end application. Read docs/STATUS.md before making changes. Never report a phase complete unless acceptance criteria have actually been verified.

- Rust core, Tauri 2 desktop, React + TypeScript + Vite UI, embedded SQLite + FTS5. No Python, Docker or database server required by users.
- Keep domain, provider adapters, storage and Tauri commands separate. Blocking SQLite work belongs on spawn_blocking, never the UI thread.
- Use actual official provider APIs; consult current official documentation for changes. Fixtures are explicitly test-only. Preserve missing metrics as null and retain source/retrieval timestamps.
- Use parameterized SQL, transactional migrations, HTTPS, bounded requests and safe rendered text. Never expose unrestricted filesystem or shell commands. No telemetry or automatic AI uploads.
- No credentials in source, logs or browser storage. Credential support must use the OS secure credential store.
- Run npm run build, npm run lint, npm test, npm run format:check, cargo fmt --check, cargo test and cargo clippy. Desktop validation additionally requires platform prerequisites and --features desktop. Record exact blockers.
- Keep npm and Cargo lockfiles. Do not publish releases or perform destructive Git operations without authorization.
- Mark later features as planned instead of creating fake integrations. Document substantive limitations, data transfers and verification evidence.
