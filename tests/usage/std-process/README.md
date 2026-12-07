# std-process

Usage cases for `std.process`: other programs run from Kavach, and this program's own costs ([spec 14.23](../../../docs/spec/14-standard-library/23-process.md)). How the cases are written: [format.md](../format.md).

**Safety.** Cases that run a program say `Needs: process` and run only in a throwaway container. The one program they run is `git`, as the conformance tests do, with arguments that change nothing. What they print is what Kavach fixes: exit codes, `NotFound` and `Denied`, lines and `none`, and `git hash-object` of a known text, as the conformance tests print it. Files a case needs are in a folder it makes itself and removes at the end (`Needs: files`). No case ends a program.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.process.run` | [run/](run/README.md) | 18 (16 positive, 1 failure, 1 negative) | - |
| `std.process.start` | [start/](start/README.md) | 8 (6 positive, 1 failure, 1 negative) | - |
| `std.process.peak_bytes` | [peak-bytes/](peak-bytes/README.md) | 5 (4 positive, 1 negative) | - |
| `std.process.cpu_ms` | [cpu-ms/](cpu-ms/README.md) | 5 (4 positive, 1 negative) | - |
| `stages`: `run`, `start` | [stages-test-needs-process.cases.toml](stages-test-needs-process.cases.toml) | 2 (2 negative) | - |
| `stages`: `cpu_ms`, `peak_bytes` | [stages-no-capability-in-a-test.cases.toml](stages-no-capability-in-a-test.cases.toml) | 2 (2 positive) | - |

## Open questions

- 14.23: which signal `child.kill()` sends on Linux and macOS, so the exit code `wait()` gives after it is fixed. Proposed: `SIGKILL`, so 137.
- format.md: `Needs: process` doesn't say which outside program a case needs (`git` here).
