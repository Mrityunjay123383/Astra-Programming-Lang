# Phase 1 parallel-for incremental backup

This patch extends the Phase 1 parallel-expression parser with the `parallel for` loop form from the Astra language specification. It also fixes parser calls to the shared `expect_keyword` helper so each call supplies its required diagnostic message.

## Apply in order

1. Reconstruct the full source archive in [phase1-match-source](../phase1-match-source/README.md).
2. Apply the parallel-expression patch described in [phase1-parallel-expression](../phase1-parallel-expression/README.md).
3. From the extracted source root, apply this patch:

```bash
patch -p1 < backups/phase1-parallel-for/parallel-for.patch
```

Patch SHA-256:

`91e36ad5a0ad3b2744e14a58e46465aa1ef8657a112db83ce405f52bc50cd65d`

## Included changes

- Bounded `parallel(limit: N) for name in iterable { ... }`.
- Unbounded `parallel for name in iterable { ... }`.
- An AST node retaining the loop binding, iterable expression, body, and optional limit.
- Two parser tests covering bounded and unbounded forms.
- Correct diagnostic-message arguments at existing `expect_keyword` call sites.

**Verification:** the patch applies cleanly after the previous parallel-expression patch. The source has 39 authored tests, not yet executed. Rust compilation remains unverified because Rust/Cargo are unavailable in the authoring environment.
