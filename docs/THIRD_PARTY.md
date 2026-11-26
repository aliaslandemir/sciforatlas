# Third-party licences

The application licence is unchanged. The owner must review MIT and the copyright attribution before publication.

DEPENDENCY_LICENSES.json inventories all locked npm packages and Cargo packages resolved with all features, including development and optional platform dependencies. THIRD_PARTY_NOTICES.txt preserves the licence/notice files available in the installed package sources. It is an inventory, not a claim that every listed dependency is shipped in a particular binary.

Regenerate after dependency changes:

```sh
npm ci
cargo fetch --manifest-path src-tauri/Cargo.toml --locked
node scripts/third-party-notices.mjs
```

An optional first argument supplies an existing Cargo metadata JSON file. The output contains package names, versions, declared licences and notice hashes, not local paths.

## Publication and distribution review

- The inventory includes MIT, Apache, BSD, ISC, Zlib, Unicode and other permissive licences, plus MPL-2.0 components. No third-party source licence is replaced by the application's MIT licence.
- Preserve copyright, licence and NOTICE texts when distributing dependencies. MPL-covered sources need appropriate source availability when distributing binaries; see the [Mozilla MPL FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/). The dependency sources are unmodified, fetched through the retained lockfiles.
- webpki-roots declares CDLA-Permissive-2.0; caniuse-lite declares CC-BY-4.0. Their notices are included where present. Some packages offer alternative licences; the inventory preserves their declarations without silently choosing one.
- Packages with an empty notices list require upstream or platform review. Some are optional npm binaries absent on this OS; others omit standalone licence texts from their published source archives. Declared SPDX metadata alone is not a complete redistribution notice audit.
- Native GTK, WebKit, system credential stores and platform runtimes are outside this package inventory. Review their distribution terms and the exact bundled artifact on each target before publishing installers.

Binary distribution clearance remains open until missing notices, platform components and source-availability requirements are reviewed. Include these notices with any eventual distribution; no installer or public release is being published by this preparation.
