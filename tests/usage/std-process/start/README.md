# std.process.start

`process.start(program, args, folder: "", env: {:}) -> Child ! ProcessError` starts `program` and gives it back running: `child.next()` gives each line it prints (`Output.Out` or `Output.Err`), `each(f)` calls `f` with each, `wait()` waits for its end and `kill()` ends it and every program it started. It needs `Process` ([spec 14.23](../../../../docs/spec/14-standard-library/23-process.md)). The cases run only `git`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-wait-for-the-end](basic-wait-for-the-end.kav) | basic | positive | `wait()` gives the exit code |
| [conformance: process-lines-come-until-none](../../../conformance/14-standard-library/process-lines-come-until-none.kav) | basic | positive | each line, then `none`; `each` stops on `false` |
| [conformance: process-output-comes-line-by-line](../../../conformance/14-standard-library/process-output-comes-line-by-line.kav) | basic | positive | `Output.Err` lines |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `start` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-runs-in-a-folder](inputs-runs-in-a-folder.kav) | inputs | positive | `folder:` |
| n/a | types | | it takes a `String`, a `[String]`, a `String` and a `{String: String}`; it has no type parameter |
| [nest-count-lines](nest-count-lines.kav) | nest | positive | `next()` inside `??` in a loop |
| [chain-start-then-wait](chain-start-then-wait.kav) | chain | positive | `.wait().code` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | the call a spawned task makes: row `start` |
| [mix-match-on-the-code.cases.toml](../mix-match-on-the-code.cases.toml) | mix | positive, 1 row | a `for` loop and a `match` on the code: row `start` |
| [edges-nothing-printed](edges-nothing-printed.kav) | edges | positive | the first `next()` is `none` |
| [misuse-next-may-be-none](misuse-next-may-be-none.kav) | misuse | negative | `Output?` kept as `Output` |
| [fails-a-path-is-not-the-name](fails-a-path-is-not-the-name.kav) | fails | failure | `./git` under `Process("git")` is `Denied` |
| [conformance: process-tasks-keep-their-names](../../../conformance/14-standard-library/process-tasks-keep-their-names.kav) | fails | failure | a task keeps its names |
| [recipes-number-each-line](recipes-number-each-line.kav) | recipes | positive | number each line as it comes, then the exit code |
| [recipes-ids-into-a-dict](recipes-ids-into-a-dict.kav) | recipes | positive | each file's short id kept in a dict by name |
| [recipes-stop-reading-at-the-first-match](recipes-stop-reading-at-the-first-match.kav) | recipes | positive | reading stops at the first match, then `wait()` |
| [stages-test-needs-process.cases.toml](../stages-test-needs-process.cases.toml), row `std.process.start` | stages | negative | `main` has every capability; a `test` block without `uses Process` is refused at check |

The methods of `Child` have folders of their own: [child-next](../child-next/README.md), [child-each](../child-each/README.md), [child-wait](../child-wait/README.md), [child-kill](../child-kill/README.md).
