# Astra

Astra is a general-purpose programming language project implemented in Rust.

## Phase 0 — approved design

- [SPEC.md](SPEC.md) — language specification and design decisions
- [ARCHITECTURE.md](ARCHITECTURE.md) — compiler architecture
- [DECISIONS.md](DECISIONS.md) — recorded decisions
- [STATUS.md](STATUS.md) — current implementation status

## Phase 1 — lexer and parser foundations

- [Initial lexer/parser snapshot](backups/phase1-source/README.md)
- [Match-pattern parser snapshot](backups/phase1-match-source/README.md)
- [Parallel-expression incremental patch](backups/phase1-parallel-expression/README.md)

The parser currently covers `match` patterns and the tuple-producing `parallel { ... }` form with an optional `limit:` option.

**Verification status:** Rust compilation and tests have not been run because Rust/Cargo are unavailable in the authoring container. These are work-in-progress source snapshots, not a working compiler release.

`CLAUDE.md` is intentionally excluded from the project backups.
