# Phase 1 parallel-expression incremental backup

This directory contains the next source change after the full snapshot in [../phase1-match-source](../phase1-match-source/README.md).

## Apply the patch

1. Reconstruct and extract the Phase 1 match-pattern source archive using the instructions in `../phase1-match-source/README.md`.
2. From the extracted project root, apply this patch:

```bash
patch -p1 < backups/phase1-parallel-expression/parallel-expression.patch
```

The patch changes only:

- `crates/astra-syntax/src/ast.rs`
- `crates/astra-syntax/src/parser.rs`

Patch SHA-256:

`7078e63cdd86210b92b4d948fc0d4c98b57696ce30d2dad7e0f6fba446775b8f`

## Included feature

- Parse tuple-producing `parallel { task_a, task_b }` expressions.
- Parse newline-separated task expressions.
- Parse the optional `parallel(limit: N) { ... }` option.
- Diagnose empty parallel blocks and unsupported option names.
- Adds three parser tests (37 authored tests in total).

**Verification:** the patch applies cleanly to the Phase 1 match-pattern snapshot. Rust compilation and test execution remain unverified because Rust/Cargo are unavailable in the authoring environment. The `parallel for` form remains pending.
