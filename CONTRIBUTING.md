# Contributing

sciforatlas is a developer preview. Focus on reproducible bugs, extraction quality and making the existing workflows easier to use.

For a bug report, include your OS, app version, steps to reproduce, and what happened. For PDF problems, identify the affected page and expected text. Share a small example only if you have permission; remove credentials, personal paths and private research material from logs and screenshots.

Before changing code, read [AGENTS.md](AGENTS.md), [the specification](docs/SPECIFICATION.md) and [current status](docs/STATUS.md). Setup and the required frontend, Rust and desktop checks are in [DEVELOPMENT.md](docs/DEVELOPMENT.md). Explain which checks passed and which could not run in your pull request.

Keep changes focused. Preserve saved data, missing metadata and source timestamps. Test fixtures belong in tests, and live provider checks are opt-in. Keep both lockfiles; regenerate dependency notices when dependencies change. Discuss new providers or substantial features before implementing them.

Do not include API keys, local databases, downloaded papers, build output or generated installers. A source contribution does not require publishing a release.
