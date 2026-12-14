# Phase 1 comptime-expression incremental backup

This patch adds the `comptime { ... }` block-expression syntax to the Astra syntax AST and parser.

## Apply in order

Start from the [Phase 1 match-pattern source archive](../phase1-match-source/README.md), then apply the following patches in sequence:

1. [Parallel-expression patch](../phase1-parallel-expression/README.md)
2. [Parallel-for patch](../phase1-parallel-for/README.md)
3. [Named-scope patch](../phase1-scope/README.md)
4. [Unsafe-expression patch](../phase1-unsafe-expression/README.md)
5. This comptime-expression patch:

```bash
patch -p1 < backups/phase1-comptime-expression/comptime-expression.patch
```

Patch SHA-256:

`854f27f2b15567a7723715f94944d93b07a5fdf7b0f5c7fc86169e176c827102`

## Included changes

- Add `Expr::Comptime { body, span }`.
- Parse `comptime { ... }` as a block expression.
- Add a valid-block parser test and a missing-block diagnostic test.
- Raises the authored test inventory to 46 across lexer, parser, and diagnostics.

**Verification:** this patch applies cleanly after the unsafe-expression patch. It represents parser/AST syntax only; it does not implement compile-time evaluation or capability restrictions. Rust compilation and tests remain unverified because Rust/Cargo are unavailable in the authoring environment.
