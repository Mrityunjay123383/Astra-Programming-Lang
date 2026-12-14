# Astra Project Status

**Current phase:** Phase 1 — lexer, parser, match-pattern, parallel-loop, named-scope, unsafe-expression, and comptime-expression foundations (unverified)
**Phase 0 approval:** Approved by the project owner on 2026-12-14
**Implementation status:** Lexer, structured diagnostics, AST nodes, Pratt parser foundations, match patterns, tuple-producing parallel expressions, bounded/unbounded parallel loops, named scope statements, unsafe block expressions, and comptime block expressions have been authored; compilation and tests have not been run.
**GitHub backup:** Phase 0 documents and Phase 1 WIP snapshots/patches are backed up in `ram1234598766-dotcom/Astra-Programming-Lang`; `CLAUDE.md` is intentionally excluded. The existing repository remains public.

## Repository publishing setup

- [x] Keep the existing public repository `ram1234598766-dotcom/Astra-Programming-Lang` (owner-approved 2026-12-14).
- [x] Add the MIT License (owner-approved 2026-12-14).
- [x] Add `CHANGELOG.md`.
- [x] Add `.gitignore` rules for Rust outputs, local environment files, and credential/key files.
- [x] Add per-user `install.sh` and `install.ps1` scripts that verify the `SHA256SUMS` release manifest before installing.
- [x] Document the requested one-line install commands at the top of README.
- [ ] Publish release archives and test installation on all target platforms; no release exists yet.
- [ ] Add and run the release workflow once the project has a buildable, testable workspace.

## Phase 0

- [x] Read the complete Astra Master Build Prompt.
- [x] Inspect the available execution environment.
- [x] Draft `SPEC.md` with grammar, type rules, and Phase 0 design recommendations.
- [x] Draft `ARCHITECTURE.md` with crate boundaries, pipeline, runtime, toolchain, and phase gates.
- [x] Record the required maintenance documents.
- [x] Owner approved the Phase 0 specification and architecture on 2026-12-14.
- [x] Back up `SPEC.md`, `ARCHITECTURE.md`, `DECISIONS.md`, and `STATUS.md` to GitHub; do not upload `CLAUDE.md`.

## Phase 1 progress

- [x] Establish the Cargo workspace and syntax/diagnostics crate boundaries.
- [x] Implement a UTF-8-safe lexer with byte spans.
- [x] Recognize Astra 0.1 keywords, ASCII identifiers, integer and decimal-float forms, punctuation/operators, and quoted/raw/multiline strings.
- [x] Retain whitespace, newlines, regular comments, and documentation comments as trivia.
- [x] Add focused lexer tests for tokens, spans, malformed numbers, strings, comments, operators, Unicode, empty input, and repeated lexing.
- [x] Correct diagnostic underline width to use Unicode scalar columns rather than UTF-8 byte length.
- [x] Add typed AST views while retaining the original lexer token/trivia stream.
- [x] Add recursive-descent parsing for function, constant, and test declarations; function parameters, generic bounds, return types, and capability clauses.
- [x] Add block parsing for bindings, return/fail, break/continue, assert/defer, for/while, assignment, and expression/tail statements.
- [x] Add Pratt expressions for unary/binary operators, precedence, calls, members, indexing, propagation, identifier lambdas, if/else, lists, maps, tuples, and block expressions.
- [x] Add parser recovery for malformed statements and a diagnostic for chained comparison/equality operators.
- [x] Add `match` expressions with enum-variant, binding, literal, tuple, and wildcard patterns; optional `if` guards; and newline-separated arms.
- [x] Add negative integer and float literal patterns.
- [x] Parse `parallel { ... }` task tuples with optional `parallel(limit: N) { ... }`, comma- or newline-separated tasks, and an empty-block diagnostic.
- [x] Add three parser tests for bounded, newline-separated, and empty parallel expressions.
- [x] Parse bounded and unbounded `parallel for name in iterable { ... }` expressions.
- [x] Add two parser tests for bounded and unbounded `parallel for` forms.
- [x] Back up the match-pattern snapshot to GitHub and verify all eight archive parts.
- [x] Push the parallel-expression parser patch to GitHub and verify it applies cleanly to the match-pattern snapshot.
- [x] Push the parallel-for parser patch to GitHub and verify it applies cleanly after the parallel-expression patch.
- [x] Push the named-scope parser patch to GitHub with sequential reconstruction instructions and checksum.
- [x] Push the unsafe-block expression patch to GitHub with sequential reconstruction instructions and checksum.
- [x] Push the comptime-block expression patch to GitHub with sequential reconstruction instructions and checksum.
- [x] Add the missing diagnostic-message arguments at all `expect_keyword` call sites.
- [ ] Run `cargo test --workspace` and `cargo fmt --check` — blocked because Rust and Cargo are absent in this container.
- [ ] Complete remaining grammar forms (parenthesized lambdas and remaining module declarations).
- [ ] Implement the canonical formatter and its idempotence tests.
- [ ] Reach the Phase 1 gate: examples parse, 50+ malformed programs yield clear diagnostics, fuzzing finds no crashes, and formatting is idempotent.

## Environment check

Checked in the available Linux x86-64 container on 2026-12-14. This is not an inspection of the owner's Windows desktop.

| Tool | Result |
|---|---|
| Rust `rustc` | Missing |
| Cargo | Missing |
| rustup | Missing |
| `rustfmt` | Missing |
| `llvm-config` | Missing |
| Clang | Present |
| `llc` | Missing |
| `lli` | Missing |
| `wasm-ld` | Present |
| Git | Present, version 2.47.3 |

An attempt to reach `static.rust-lang.org` failed because DNS resolution is unavailable in this container. No installation was performed. The existing Clang/LLD 17 tools are not a substitute for the approved LLVM 23 backend toolchain.

## Current limitations

- The Rust code is **not verified**. The 46 tests are authored but have not been executed; no claim is made that the code compiles or passes tests.
- The initial parser and AST foundation are authored, but the parser does not yet cover the complete EBNF grammar.
- The canonical formatter and fuzzing harness are not implemented yet.
- No code from Phase 1 has been compiled or run, and no code is represented as release-ready. The parallel and scope parser nodes do not implement runtime concurrency semantics; the unsafe block node is syntax-only and does not execute unsafe operations; the comptime block node does not evaluate code at compile time.
- The project owner requested that each completed work slice be backed up to GitHub before the next slice begins. Each completed Phase 1 slice is being backed up before proceeding. The main source snapshot and incremental parallel-expression/parallel-for patches are explicitly unverified work in progress until Rust tests can run.

## Release and installer contract

Planned release asset names: `astra-linux-x86_64.tar.gz`, `astra-windows-x86_64.zip`, `astra-macos-aarch64.tar.gz`, and `astra-macos-x86_64.tar.gz`, plus a `SHA256SUMS` file. Installers deliberately fail with a clear message while no release exists. They have not yet been tested against real release assets or on all operating systems.

## Rule

Do not proceed to Phase 2 until the entire Phase 1 gate has been implemented and verified, with real command output, and the project owner has reviewed the Phase 1 report.
### Repository setup verification (2026-12-14)

- [x] Confirmed the existing repository is public and retained its canonical name, `Astra-Programming-Lang`.
- [x] Verified the canonical raw GitHub URLs for both installer scripts return their committed contents. The earlier short `/astra` slug redirects on the GitHub API but did not resolve through raw.githubusercontent.com, so README uses the working canonical raw URLs.
- [x] Ran `sh -n install.sh` successfully in the authoring environment.
- [x] Exercised the installer's SHA-256 manifest filename lookup with a representative checksum line.
- [x] Reviewed the new setup files for common credential/token/private-key patterns; no matches were found. This is a targeted text scan, not a substitute for GitHub secret-scanning configuration.
- [ ] Validate `install.ps1` with PowerShell and run it on Windows; neither `pwsh` nor `powershell` is installed in the authoring environment.
- [ ] Test actual downloads and installation on Linux x64, Windows x64, macOS Apple Silicon, and macOS Intel after release assets exist.
- [ ] Add the release workflow once the source is a buildable root Cargo workspace and the phase test gates can run.

The authenticated GitHub connector was used for repository writes because the `gh` CLI is not installed in the authoring environment. No GitHub token was requested or written into project files.


## Automated Phase 1 bootstrap validation

- [x] Add a GitHub Actions workflow that reconstructs the match-pattern snapshot and applies the five incremental parser patches in documented order.
- [x] Verify SHA-256 digests for the source archive and every incremental patch before use.
- [x] Run `cargo fmt --all`, verify with `cargo fmt --all -- --check`, run `cargo test --workspace`, and scan for common credential patterns before source promotion.
- [ ] Confirm the first workflow run completes successfully.
- [ ] Confirm the validated workspace is promoted into the repository root; if any validation step fails, no source promotion commit is made.

The workflow uses a clean Ubuntu runner with the stable Rust toolchain. Its source-promotion step is gated on successful reconstruction, patch application, formatting, tests, and the targeted scan. This validation does not satisfy the full Phase 1 gate by itself.


The bootstrap formats the reconstructed source tree before checking formatting. This allows the checked-in snapshot to be normalized by rustfmt while still ensuring that the promoted tree passes the formatting check.
