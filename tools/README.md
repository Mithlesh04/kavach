# tools/

Everything a developer touches besides the language itself. Good tools matter as much as good syntax.

| Folder | Tool | Job |
|---|---|---|
| [cli/](cli/README.md) | `kavach` (`kv` in the release archives) | Every command of spec 10.5 that is built: `new`, `run`, `build`, `test`, `check`, `fmt`, `fix`, `add`, `update`, `audit`, `approvals`, `proto`, `svd`, `version`, and the AI tools and servers below |
| [fmt/](fmt/README.md) | formatter (`kavach-fmt`) | One official code style, no options to argue about (spec 12.7) |
| [svd/](svd/README.md) | register blocks (`kavach svd`) | Typed register blocks for a chip from its CMSIS-SVD file (spec 6.5) |
| [lsp/](lsp/README.md) | language server (`kavach-lsp`) | `kavach lsp` for any editor: errors as you type, hover with docs, go to definition (modules and files too), references, call hierarchy, rename, completion, colors and quick fixes (spec 13.12); the fixes `kavach fix` applies |
| [ai/](ai/README.md) | AI tooling | Token-saving tools (spec 13): `outline`, `query`, `context`, the project index, JSON messages with fixes, and the MCP server (`kavach mcp`) |
| [playground/](playground/README.md) | playground engine | Checks a program for the docs site's playground, in the browser as WASI ([decision 0078](../docs/decisions/0078-browser-playground.md)) |
| [speedkit/](speedkit/README.md) | speed kit runner (`compare`) | Times ready-built Kavach and C++ programs against each other on any machine, for the speed kit download |
| [usage-corpus/](usage-corpus/README.md) | usage corpus tool (`kavach-usage-corpus`) | For this repository only, not part of `kavach`: checks, indexes and searches the usage cases in `tests/usage/` without running them, and gives the docs site each spec section's cases ([usage-tests.md](../docs/architecture/usage-tests.md)) |
| [fuzz/](fuzz/README.md) | differential fuzzer (`kavach-fuzz`) | For this repository only: generates well-typed programs that always end, runs each in the interpreter, Cranelift and LLVM, and keeps those whose runs differ, made smaller |

**Status:** every tool here works. Not built yet: `kavach api check`, `repl`, `eval` and `build --release` (spec 10.5), `kavach edit` (13.5), `fix --option` and `audit --panics` (11.10), and a package registry (Phase 3). The gaps found in the tools are in [tooling-review.md](../docs/architecture/tooling-review.md).
