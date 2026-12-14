# Phase 1 source backup (base64-split archive)

The archive is stored as ordered base64 text parts because the GitHub content uploader used for this backup accepts text payloads.

To reconstruct the original XZ archive, concatenate the part files in numeric order, then decode:

```bash
cat astra-phase1-source-wip.tar.xz.b64.part01 \
    astra-phase1-source-wip.tar.xz.b64.part02 \
    astra-phase1-source-wip.tar.xz.b64.part03 \
    astra-phase1-source-wip.tar.xz.b64.part04 \
    astra-phase1-source-wip.tar.xz.b64.part05 \
    astra-phase1-source-wip.tar.xz.b64.part06 \
    astra-phase1-source-wip.tar.xz.b64.part07 > archive.b64

base64 --decode archive.b64 > astra-phase1-source-wip.tar.xz
tar -xJf astra-phase1-source-wip.tar.xz
```

The archive contains the Phase 1 Rust workspace source (syntax lexer/parser/AST and diagnostics). It excludes `CLAUDE.md`.

**Verification status:** source-authored static smoke checks only. Rust compilation and tests were not run because Rust/Cargo are unavailable in the authoring container.
