# Phase 1 named-scope incremental backup

This patch adds the `scope name { ... }` statement syntax to the Astra parser. It is a syntax/AST change only; it does not implement structured task scheduling, cancellation, or runtime concurrency.

## Apply in order

Starting from the source archive in [phase1-match-source](../phase1-match-source/README.md):

1. Reconstruct and extract the match-pattern source archive.
2. Apply [the parallel-expression patch](../phase1-parallel-expression/README.md).
3. Apply [the parallel-for patch](../phase1-parallel-for/README.md).
4. From the extracted source root, apply this patch:

```bash
patch -p1 < backups/phase1-scope/scope.patch
```

Patch SHA-256:

`7eb65e54e653c06c0a5b555f731de6edc85aa561aeedbd394fd90d774ffe1080`

## Included changes

- Add `Statement::Scope { name, body, span }` to the syntax AST.
- Parse named scope statements.
- Support nested scope statements.
- Emit a diagnostic when the scope name is missing.
- Add three parser tests (42 authored tests in total across lexer, parser, and diagnostics).

**Verification:** the patch applies cleanly to the exact Phase 1 parallel-for baseline. Cargo tests and compilation remain unverified because Rust/Cargo are unavailable in the authoring environment.
