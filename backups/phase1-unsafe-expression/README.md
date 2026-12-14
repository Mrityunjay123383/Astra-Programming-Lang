# Phase 1 unsafe-block incremental backup

This patch adds the `unsafe { ... }` expression form to the Astra syntax AST and parser.

## Apply in order

Starting from the source archive in [phase1-match-source](../phase1-match-source/README.md):

1. Reconstruct and extract the match-pattern source archive.
2. Apply the [parallel-expression patch](../phase1-parallel-expression/README.md).
3. Apply the [parallel-for patch](../phase1-parallel-for/README.md).
4. Apply the [named-scope patch](../phase1-scope/README.md).
5. From the extracted source root, apply this patch:

```bash
patch -p1 < backups/phase1-unsafe-expression/unsafe-expression.patch
```

Patch SHA-256:

`c714f64aacc04982aa6b32f09d64b9b39cc4377e9efef8486f38a1150cad48eb`

## Included changes

- Add `Expr::Unsafe { body, span }`.
- Parse `unsafe { ... }` as an expression, including when used as a block tail.
- Add a diagnostic test for a missing block.
- Add two parser tests (44 authored tests in total).

**Verification:** this patch applies cleanly after the named-scope patch. It only represents syntax/AST parsing; no unsafe execution or FFI behavior is implemented here. Rust compilation and test execution remain unverified because Rust/Cargo are unavailable in the authoring environment.
