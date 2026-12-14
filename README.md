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

The second snapshot adds `match` expressions, enum variants, bindings, literal and tuple patterns, wildcards, negative numeric patterns, and optional `if` guards.

**Verification status:** Rust compilation and tests have not been run because Rust/Cargo are unavailable in the authoring container. The snapshots are explicitly work in progress.

`CLAUDE.md` is intentionally excluded from the project backups.
