# scripts/

Helper scripts for developing Kavach itself: building everything, running all tests, release packaging.

| Script | Does |
|---|---|
| `run-benchmarks.sh` / `run-benchmarks.ps1` | Builds and times [benchmarks/loops](../benchmarks/loops/README.md) in Kavach and C++ (`g++ -O2`). Linux or WSL. |
| `check-repo.sh` / `check-repo.ps1` | Fails on files over 500 lines, broken relative Markdown links, and source files without the license header ([decision 0133](../docs/decisions/0133-license-headers.md)), in the files git keeps (what `.gitignore` leaves out is skipped). Run before finishing any change. |
| `add-license-headers.sh` / `add-license-headers.ps1` | Adds the license header, with this year, to every source file `check-repo` reports without one, or to the files named. Never changes a header already there ([decision 0133](../docs/decisions/0133-license-headers.md)). |
| `package-vscode.sh` / `package-vscode.ps1` | Packages the VS Code extension as `.kavach/kavach-vscode-<version>.vsix`, without npm ([editors/vscode](../editors/vscode/README.md#install)). |
| `package-kavach.sh` / `package-kavach.ps1` | Packages an installable Kavach for this machine as `.kavach/dist/kavach-<version>-<system>-<arch>.tar.gz` (`.zip` on Windows) with a `.sha256`: `bin/` (`kavach`, `kv`), `lib/` (the runtime library), `llvm/` (`opt`, `llc`), and the licences of everything in it ([decision 0080](../docs/decisions/0080-installing-kavach.md)). Needs rustup's `llvm-tools`. |
| `list-licenses.sh` / `list-licenses.ps1` | Writes the licences of every crate linked into what we ship on this system into one file, each text once; `package-kavach` puts it in the archive as `THIRD-PARTY-LICENSES.txt`. A crate without a licence file points to a text another crate brings. Fails on one with no text, whose source isn't found, or that is only under a GPL. |
| `package-speed-kit.sh` / `package-speed-kit.ps1` | Packages the speed kit as `.kavach/dist/kavach-speed-<version>-<system>-<arch>.tar.gz` (`.zip` on Windows): each benchmark with a C++ twin that runs alone, built in Kavach and C++, their source, and [`compare`](../tools/speedkit/README.md). |
| `install-kavach.sh` / `install-kavach.ps1` | Installs Kavach for users: downloads the newest release archive (or `--from <file>` / `-From <file>`), unpacks it to `~/.kavach` (`%LOCALAPPDATA%\Kavach` on Windows), puts `kavach` on the path, and says what to install when the linker is missing. |
| `memcheck.sh` / `memcheck.ps1` | Runs the native runtime under AddressSanitizer, Valgrind, ThreadSanitizer and Miri in a Linux container (Docker, image `kavach-memcheck` built on `kavach-linux-gate`): runtime/native's own tests, and conformance programs built against a checked runtime library ([memcheck.md](../docs/architecture/memcheck.md)). The log goes to `.kavach/memcheck/`. |
| `fit-normal-table.kav` | Fits the table of the `Float32` normal of keyed random numbers ([decision 0181](../docs/decisions/0181-keyed-random-numbers.md)) and prints it, checked against its bound, for `stdlib/random/quantile.kav`: `kavach run scripts/fit-normal-table.kav`. The table is frozen; the script shows how it was made. Written in Kavach, so it runs everywhere. |
| `install-hooks.sh` / `install-hooks.ps1` | Makes git use the hooks in `hooks/`. Run once per clone. |
| `hooks/commit-msg` | Rejects long commit messages and AI co-authors ([AGENTS.md, section 10](../AGENTS.md#10-commits-and-pull-requests)). |
| `hooks/pre-commit` | In a parallel session's worktree: refuses commits on `main` and files outside the session's claim ([AGENTS.md, section 11](../AGENTS.md#11-working-in-parallel)). |
| `hooks/pre-push` | Refuses pushes from a worktree: only the main checkout pushes ([AGENTS.md, section 11](../AGENTS.md#11-working-in-parallel)). |

Keep each script small and name it after what it does (`build-all.sh`, `release.sh`). Every script must also work on Windows (provide a `.ps1` twin, or write it in Kavach once the CLI works). Git hooks in `hooks/` are the exception: they are sh scripts, and Git for Windows runs them with its own sh.
