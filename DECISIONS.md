# Astra Decision Log

**Status:** Proposed decisions only; none are owner-approved yet.

| ID | Topic | Proposed decision | Reason / trade-off | Status |
|---|---|---|---|---|
| D001 | Browser I/O | Ordinary source style with compiler-generated suspension/state-machine lowering; prototype before web phase; callback API fallback. | Preserves simple source but adds major compiler complexity. | Proposed |
| D002 | Reference counts | Non-atomic task-local COW values; atomic `Shared` and cross-task handles; immutable transfer uses safe copies/freezing. | Keeps local copies fast and shared mutation explicit. | Proposed |
| D003 | Interpreter C FFI | Native-only ABI bridge (libffi-style) behind an optional feature; approve dependency first. | Supports `astra run` FFI but adds packaging and ABI complexity. | Proposed |
| D004 | LLVM distribution | Interpreter/check do not need LLVM; native/wasm build uses a pinned optional backend with installer assistance. | Avoids forcing LLVM on beginner users. | Proposed |
| D005 | LLVM/Inkwell versions | LLVM 23.1.7 with Inkwell 0.11.0 `llvm23-1`; pin exact patch in CI. | Current supported combination according to published Inkwell docs and LLVM release line. | Proposed |
| D006 | Heterogeneous trait values | Explicit `dyn Trait` object syntax and `List<dyn Trait>`. | Exposes type erasure and dynamic dispatch costs. | Proposed |
| D007 | Function effects | Capability set is part of function types: `fn(...) -> T uses ...`. | Prevents higher-order function values from hiding effects. | Proposed |
| D008 | Package majors | Permit multiple major versions under explicit aliases; one resolved version per major identity. | Reduces dependency conflicts without silently mixing types. | Proposed |
| D009 | Parser representation | Lossless token/trivia representation plus typed AST views. | Needed for formatter and LSP; plain AST loses comments/formatting. | Proposed |
| D010 | Error model | Built-in `Error`, explicit `T!`, `?` propagation; panic remains separate. | Separates expected failures from programmer errors. | Proposed |
| D011 | Public repository and license | Keep the existing public repository `ram1234598766-dotcom/Astra-Programming-Lang` and publish under the MIT License. | Preserves the existing repository and enables broad reuse with attribution and license notice. | Approved by project owner 2026-12-14 |
