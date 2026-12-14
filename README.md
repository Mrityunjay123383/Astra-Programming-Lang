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
- [Parallel-expression patch](backups/phase1-parallel-expression/README.md)
- [Parallel-for patch](backups/phase1-parallel-for/README.md)
- [Named-scope statement patch](backups/phase1-scope/README.md)
- [Unsafe-block expression patch](backups/phase1-unsafe-expression/README.md)

The parser currently covers `match` patterns, tuple-producing `parallel { ... }`, bounded/unbounded `parallel for`, named `scope` statements, and `unsafe { ... }` expressions.

**Verification status:** Rust compilation and tests have not been run because Rust/Cargo are unavailable in the authoring container. These are work-in-progress source snapshots, not a working compiler release. Parallel and scope support is syntax/AST only, not runtime concurrency.

`CLAUDE.md` is intentionally excluded from the project backups.
