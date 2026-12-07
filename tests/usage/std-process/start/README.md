# std.process.start

`process.start(program, args, folder: "", env: {:}) -> Child ! ProcessError` starts `program` and gives it back running: `child.next()` gives each line it prints (`Output.Out` or `Output.Err`), `each(f)` calls `f` with each, `wait()` waits for its end and `kill()` ends it and every program it started. It needs `Process` ([spec 14.23](../../../../docs/spec/14-standard-library/23-process.md)). The cases run only `git`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-wait-for-the-end](basic-wait-for-the-end.kav) | basic | positive | `wait()` gives the exit code |
| [inputs-runs-in-a-folder](inputs-runs-in-a-folder.kav) | inputs | positive | `folder:` |
| [nest-count-lines](nest-count-lines.kav) | nest | positive | `next()` inside `??` in a loop |
| [chain-start-then-wait](chain-start-then-wait.kav) | chain | positive | `.wait().code` |
| [edges-nothing-printed](edges-nothing-printed.kav) | edges | positive | the first `next()` is `none` |
| [fails-a-path-is-not-the-name](fails-a-path-is-not-the-name.kav) | fails | failure | `./git` under `Process("git")` is `Denied` |
| [misuse-next-may-be-none](misuse-next-may-be-none.kav) | misuse | negative | `Output?` kept as `Output` |
| [conformance: process-lines-come-until-none](../../../conformance/14-standard-library/process-lines-come-until-none.kav) | basic | positive | each line, then `none`; `each` stops on `false` |
| [conformance: process-output-comes-line-by-line](../../../conformance/14-standard-library/process-output-comes-line-by-line.kav) | basic | positive | `Output.Err` lines |
| [conformance: process-tasks-keep-their-names](../../../conformance/14-standard-library/process-tasks-keep-their-names.kav) | fails | failure | a task keeps its names |
| [recipes-number-each-line](recipes-number-each-line.kav) | recipes | positive | number each line as it comes, then the exit code |
| [stages-test-needs-process.cases.toml](../stages-test-needs-process.cases.toml), row `std.process.start` | stages | negative | `main` has every capability; a `test` block without `uses Process` is refused at check |

`kill()` has no case: the spec doesn't say which signal ends the program, so the exit code after it isn't fixed (see the group README).
