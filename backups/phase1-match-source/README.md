# Phase 1 match-pattern source backup

This archive is a source-only snapshot of the Astra Phase 1 lexer/parser work, including the newly added `match` expression and pattern support.

## Reconstruct

Concatenate the eight ordered base64 parts, decode them, verify the checksum, and extract:

```bash
cat astra-phase1-match-source-wip.tar.xz.b64.part01 \
    astra-phase1-match-source-wip.tar.xz.b64.part02 \
    astra-phase1-match-source-wip.tar.xz.b64.part03 \
    astra-phase1-match-source-wip.tar.xz.b64.part04 \
    astra-phase1-match-source-wip.tar.xz.b64.part05 \
    astra-phase1-match-source-wip.tar.xz.b64.part06 \
    astra-phase1-match-source-wip.tar.xz.b64.part07 \
    astra-phase1-match-source-wip.tar.xz.b64.part08 > archive.b64

base64 --decode archive.b64 > astra-phase1-match-source-wip.tar.xz
sha256sum astra-phase1-match-source-wip.tar.xz
tar -xJf astra-phase1-match-source-wip.tar.xz
```

Expected SHA-256:

`6cd4f9d6223dfdb512678039294f54546eefc495b67a92bb627dff9ca93af263`

The archive includes `Cargo.toml`, `.gitignore`, the `crates/` Rust source and tests directory. It deliberately excludes `CLAUDE.md`, `.git/`, and build artifacts.

## Contents and verification

- Lexer, source spans, AST, parser, and structured diagnostics.
- `match` expressions with enum variants, bindings, literal, tuple, wildcard, negative numeric patterns, and optional `if` guards.
- 34 authored Rust tests across lexer, parser, and diagnostics.

**Important:** this is an unverified work-in-progress snapshot. Rust/Cargo are unavailable in the authoring environment, so compilation and test execution are still pending. Static checks and archive integrity checks passed; these do not replace `cargo test`.
