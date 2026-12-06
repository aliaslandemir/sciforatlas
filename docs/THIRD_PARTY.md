# Third-party licences

The repository uses MIT, copyright 2026 sciforatlas contributors. The licence and attribution are retained; dependency licences are separate.

DEPENDENCY_LICENSES.json inventories all locked npm packages and Cargo packages resolved with all features, including development and optional platform dependencies. THIRD_PARTY_NOTICES.txt preserves the licence/notice files available in the installed package sources. It is an inventory, not a claim that every listed dependency is shipped in a particular binary.

Regenerate after dependency changes:

```sh
npm ci
cargo fetch --manifest-path src-tauri/Cargo.toml --locked
node scripts/third-party-notices.mjs
```

An optional first argument supplies an existing Cargo metadata JSON file. The output contains package names, versions, declared licences and notice hashes, not local paths.

## Source publication review — 2026-12-06

The candidate source tree contains application source, project-authored icons and synthetic fixtures, documentation and screenshots, lockfiles, and collected dependency notices. No vendored dependency source, minified dependency bundle, downloaded paper, database or installer was found in the candidate or the three reachable commits. Build dependencies are fetched from their registries; this source publication does not distribute those binaries or dependency source archives.

The full MIT copyright and permission notice is present in LICENSE and must accompany copies of this source ([MIT terms](https://opensource.org/license/mit)). Existing third-party notices retain their own attributions. The PDF libraries pdf-inspector and lopdf declare MIT; their notices are included. The screenshots show the synthetic fixture, not a third-party article. No missing source-publication notice was identified. This repository review cannot establish rights to undisclosed copied material; contributors remain responsible for what they submit.

The all-platform inventory now has 923 entries and 435 distinct notice texts. Its 111 entries without installed notice files are not 111 missing files from this source distribution: they include optional platform packages and registry packages with no separate notice file. They remain a binary-packaging review item. In particular, the inventory is not a substitute for checking what each installer actually ships.

## Binary distribution — not cleared

[MPL source-availability requirements](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) apply when distributing compiled MPL components. Resolve the exact per-platform dependency set, ship applicable notices, and provide recipients a reliable source location for the covered versions before distributing executables. Merely retaining a Cargo lockfile is not treated here as a completed source-availability offer.

The following obligations remain:

- The inventory includes MIT, Apache, BSD, ISC, Zlib, Unicode and other permissive licences, plus MPL-2.0 components. No third-party source licence is replaced by the application's MIT licence.
- Preserve copyright, licence and NOTICE texts when distributing dependencies. MPL-covered sources need appropriate source availability when distributing binaries; see the [Mozilla MPL FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/). The dependency sources are unmodified, fetched through the retained lockfiles.
- webpki-roots declares CDLA-Permissive-2.0; caniuse-lite declares CC-BY-4.0. Their notices are included where present. Some packages offer alternative licences; the inventory preserves their declarations without silently choosing one.
- Packages with an empty notices list require upstream or platform review. Some are optional npm binaries absent on this OS; others omit standalone licence texts from their published source archives. Declared SPDX metadata alone is not a complete redistribution notice audit.
- Native GTK, WebKit, system credential stores and platform runtimes are outside this package inventory. Review their distribution terms and the exact bundled artifact on each target before publishing installers.

Binary distribution clearance remains open until missing notices, platform components and source-availability requirements are reviewed. Include these notices with any eventual distribution; no installer or public release is being published by this preparation.
