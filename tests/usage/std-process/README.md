# std-process

Usage cases for `std.process`: other programs run from Kavach, and this program's own costs ([spec 14.23](../../../docs/spec/14-standard-library/23-process.md)). How the cases are written: [format.md](../format.md).

**Safety.** Cases that run a program say `Needs: process` and run only in a throwaway container. The one program they run is `git`, as the conformance tests do, with arguments that change nothing. What they print is what Kavach fixes: exit codes, `NotFound` and `Denied`, lines and `none`, and `git hash-object` of a known text, as the conformance tests print it. Files a case needs are in a folder it makes itself and removes at the end (`Needs: files`). No case ends a program but `child-kill`'s, which end only a `sleep 30` they started themselves, on Linux and macOS.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.process.run` | [run/](run/README.md) | 20 (18 positive, 1 failure, 1 negative) | - |
| `std.process.start` | [start/](start/README.md) | 10 (8 positive, 1 failure, 1 negative) | - |
| `std.process.peak_bytes` | [peak-bytes/](peak-bytes/README.md) | 7 (6 positive, 1 negative) | - |
| `std.process.cpu_ms` | [cpu-ms/](cpu-ms/README.md) | 7 (6 positive, 1 negative) | - |
| `std.process.Child.next` | [child-next/](child-next/README.md) | 8 (8 positive) | - |
| `std.process.Child.each` | [child-each/](child-each/README.md) | 11 (10 positive, 1 negative) | - |
| `std.process.Child.wait` | [child-wait/](child-wait/README.md) | 10 (9 positive, 1 negative) | - |
| `std.process.Child.kill` | [child-kill/](child-kill/README.md) | 8 (7 positive, 1 negative) | - |
| `stages`: `run`, `start` | [stages-test-needs-process.cases.toml](stages-test-needs-process.cases.toml) | 2 (2 negative) | - |
| `stages`: `cpu_ms`, `peak_bytes` | [stages-no-capability-in-a-test.cases.toml](stages-no-capability-in-a-test.cases.toml) | 2 (2 positive) | - |
| `forms`: `run`, `start` | [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | 2 (2 positive) | - |
| `places`: `run`, `start` | [places-in-a-spawned-task.cases.toml](places-in-a-spawned-task.cases.toml) | 2 (2 positive) | - |
| `mix`: `run`, `start` | [mix-match-on-the-code.cases.toml](mix-match-on-the-code.cases.toml) | 2 (2 positive) | - |
| `places`: `cpu_ms`, `peak_bytes` | [places-costs-in-a-spawned-task.cases.toml](places-costs-in-a-spawned-task.cases.toml) | 2 (2 positive) | - |
| `mix`: `cpu_ms`, `peak_bytes` | [mix-costs-in-a-for-loop.cases.toml](mix-costs-in-a-for-loop.cases.toml) | 2 (2 positive) | - |

## Open questions

- format.md: `Needs: process` doesn't say which outside program a case needs (`git` here).
