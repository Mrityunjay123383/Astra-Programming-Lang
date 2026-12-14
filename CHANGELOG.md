# Changelog

All notable changes to Astra are recorded here.

The project is in pre-release development. Changes remain under **Unreleased** until the release gates are satisfied.

## [Unreleased]

### Added
- Phase 0 language specification, architecture, decision log, and project status; Phase 0 approval recorded on 2026-12-14.
- Root Cargo workspace with astra-diagnostics and astra-syntax crates.
- UTF-8-safe lexer, source spans, trivia retention, structured diagnostics, and Unicode-aware diagnostic rendering.
- Typed AST and recursive-descent / Pratt parser for expressions, statements, functions, constants, tests, records, enums, traits, implementations, imports, and external declarations.
- Parenthesized typed/inout lambdas, match patterns and guards, parallel expressions, parallel-for, named scopes, and syntax-only unsafe/comptime blocks.
- Token-aware canonical formatter with idempotence and literal/comment-preservation tests.
- A 50-program malformed-source diagnostics corpus spanning 10 invalid forms, plus a deterministic UTF-8 fuzz-corpus test.
- Windows-local validation: formatting check, workspace check, and all 55 workspace tests pass.

### Notes
- The 55 passing tests cover the diagnostics and syntax crates only; they do not prove that later compiler phases or runtime semantics exist.
- Parallel, scope, unsafe, and comptime are syntax-only at this stage.
- No installable compiler release or platform release archives have been published.
- The GitHub Actions bootstrap run is still pending hosted-runner allocation; local Windows verification is recorded separately in STATUS.md.
