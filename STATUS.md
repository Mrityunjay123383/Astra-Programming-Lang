# Astra Project Status

**Current phase:** Phase 0 — specification and architecture review  
**Implementation status:** No compiler code written  
**Approval status:** Awaiting owner approval

## Phase 0 deliverables

- [x] Read the complete Astra Master Build Prompt.
- [x] Inspect the available execution environment.
- [x] Draft `SPEC.md` with grammar, type rules, and Phase 0 design recommendations.
- [x] Draft `ARCHITECTURE.md` with crate boundaries, pipeline, runtime, toolchain, and phase gates.
- [x] Record the required maintenance documents.
- [ ] Owner reviews and approves the specification and architecture.

## Environment check

Checked in the available Linux x86-64 container on 2026-12-13. This is not an inspection of the owner's Windows desktop.

| Tool | Result |
|---|---|
| Rust `rustc` | Missing |
| Cargo | Missing |
| rustup | Missing |
| `llvm-config` | Missing |
| Clang | Present, version 17.0.0 |
| `llc` | Missing |
| `lli` | Missing |
| `wasm-ld` | Present, version 17.0.0 |
| LLD / `ld.lld` | Present, version 17.0.0 |
| GNU `ld` | Present, version 2.44 |
| Git | Present, version 2.47.3 |
| CMake | Present, version 3.31.6 |
| Ninja | Present, version 1.12.1 |
| Python | Present, version 3.13.5 |

The available Clang/LLD 17 toolchain is not the proposed LLVM 23.1.x development toolchain. Do not use this container state as evidence that Astra can compile.

## Phase 0 risks to settle

See `SPEC.md` §21 and `ARCHITECTURE.md` §14. Most notably: browser suspension lowering, `Shared` cycle collection, cross-task value transfer, interpreter C FFI, and explicit `dyn Trait` syntax.

## Rule

Do not write compiler implementation code until the owner replies **approved** to the Phase 0 documents.