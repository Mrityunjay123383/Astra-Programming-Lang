# Changelog

All notable changes to Astra will be recorded here.

The project is currently in pre-release development. Until the Phase 3 release
gate is satisfied, changes are recorded under **Unreleased** and no versioned
release is published.

## [Unreleased]

### Added
- Phase 0 language specification, architecture, decision log, and project status.
- Phase 1 lexer, diagnostics, syntax AST, and initial parser work-in-progress snapshots.
- Parser syntax snapshots for match patterns, parallel expressions, parallel-for
  loops, named scopes, unsafe blocks, and comptime blocks.
- A test-gated GitHub Actions workflow to reconstruct the Phase 1 snapshot,
  verify archive and patch checksums, format and verify Rust source, run workspace
  tests, scan for common credential patterns, and promote source only after validation succeeds.
- MIT license.
- Repository ignore rules.
- Checksum-verifying per-user install scripts for macOS, Linux, and Windows.
- Documentation of the planned release archive names and SHA-256 manifest.

### Notes
- Rust compilation and tests have not yet been run in the authoring environment.
- The new Phase 1 workflow must complete successfully before the source snapshot
  is promoted into the repository root.
- There are no published releases or downloadable compiler binaries yet.
- No installer can complete successfully until a compatible GitHub Release
  provides the expected platform archive and `SHA256SUMS` asset.
