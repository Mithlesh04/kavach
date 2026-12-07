# std.cli.on_stop

`cli.on_stop(grace: 10.seconds) -> StopHold` takes a hold on the program's stop (5.8): while it is held, the first Ctrl+C, `SIGTERM` or closed terminal lets the program finish its work for at most `grace`. `hold.asked()` says whether a stop was asked for, and `hold.done()` lets go. It needs no capability. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

A case can't send its program a stop signal, so every case here runs with no stop asked.

| Case | Category | Check | About |
|---|---|---|---|
| [conformance: cli-on-stop-needs-no-capability](../../../conformance/14-standard-library/cli-on-stop-needs-no-capability.kav) | basic | positive | take a hold, ask, let go |
| n/a | forms | | not required for a function |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the grace left out, in seconds, in milliseconds |
| [nest-inside-an-if](nest-inside-an-if.kav) | nest | positive | asked inside an `if` |
| [chain-let-go-then-ask](chain-let-go-then-ask.kav) | chain | positive | `done`, then `asked` |
| [edges-two-holds-at-once](edges-two-holds-at-once.kav) | edges | positive | two holds, both let go |
| [misuse-grace-as-a-number](misuse-grace-as-a-number.kav) | misuse | negative | a bare number for the grace |
| n/a | fails | | nothing fails without a stop signal, which a case can't send |
| [recipes-finish-the-batch](recipes-finish-the-batch.kav) | recipes | positive | a batch saved under a hold, then let go |
| n/a | stages | | `on_stop` needs no capability and the spec gives it no rule that differs by stage; a case can't send a stop signal |
