# Astra

Astra is a general-purpose, statically typed programming language project implemented in Rust.

## Install

**macOS / Linux**
```sh
curl -fsSL https://raw.githubusercontent.com/ram1234598766-dotcom/Astra-Programming-Lang/main/install.sh | sh
```

**Windows PowerShell**
```powershell
irm https://raw.githubusercontent.com/ram1234598766-dotcom/Astra-Programming-Lang/main/install.ps1 | iex
```

The installers use per-user directories, verify the downloaded archive against the release's `SHA256SUMS`, and add the install directory to your user PATH. Supported planned release packages are Linux x64, Windows x64, macOS Apple Silicon, and macOS Intel.

**No installable release is published yet.** The commands above will report that no tested release is available until a release is published with the platform archives and checksum manifest. Do not treat the current Phase 1 source snapshots as installable binaries.

## Project status

**Status:** Phase 1 — work in progress

The lexer, diagnostics, syntax AST, and initial parser features are being developed. Current parser work includes `match` patterns, tuple-producing `parallel { ... }`, bounded/unbounded `parallel for`, named `scope` statements, and `unsafe { ... }` / `comptime { ... }` block expressions.

**Verification:** Rust compilation and tests have not yet been run in the authoring environment because Rust/Cargo are unavailable. These are WIP snapshots, not a working compiler release. The parallel and scope parser nodes do not implement runtime concurrency; the unsafe and comptime nodes are syntax-only.

## Phase 1 validation

The [Phase 1 validation workflow](.github/workflows/phase1-validation.yml) reconstructs the latest checksummed source snapshot, applies its parser patches in order, and runs formatting and workspace tests on a clean Rust runner. It promotes the reconstructed Rust source into the repository root only after all checks and a targeted credential scan pass. A failed check blocks that promotion. This bootstrap validates the current source snapshot; it does not by itself complete the broader Phase 1 gate for grammar coverage, formatter implementation, diagnostic corpus, or fuzzing.

## Design and progress

- [SPEC.md](SPEC.md) — language specification and design
- [ARCHITECTURE.md](ARCHITECTURE.md) — compiler architecture
- [DECISIONS.md](DECISIONS.md) — recorded decisions
- [STATUS.md](STATUS.md) — current implementation status
- [CHANGELOG.md](CHANGELOG.md) — project changes
- [LICENSE](LICENSE) — MIT License

## Phase 1 source backups

- [Initial lexer/parser snapshot](backups/phase1-source/README.md)
- [Match-pattern parser snapshot](backups/phase1-match-source/README.md)
- [Parallel-expression patch](backups/phase1-parallel-expression/README.md)
- [Parallel-for patch](backups/phase1-parallel-for/README.md)
- [Named-scope statement patch](backups/phase1-scope/README.md)
- [Unsafe-block expression patch](backups/phase1-unsafe-expression/README.md)
- [Comptime-block expression patch](backups/phase1-comptime-expression/README.md)

`CLAUDE.md` is intentionally excluded from backups.
