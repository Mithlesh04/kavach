# std.cli.StopHold.asked

`hold.asked() -> Bool` says whether a stop has been asked for (Ctrl+C, `SIGTERM`, a closed terminal, or a signal named in `also`) while the hold from `cli.on_stop` is held ([spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md), [5.8](../../../../docs/spec/05-errors.md)). A case can't send its program a stop signal, so every case here runs with no stop asked, and `asked()` is `false`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-stop-asked](basic-no-stop-asked.kav) | basic | positive | `false` with no stop asked |
| n/a | forms | | one form, a method with no argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs, types | | it takes no argument and gives a `Bool`; it has no type parameter |
| [nest-in-a-while-condition](nest-in-a-while-condition.kav) | nest | positive | inside a `while` condition, with `not` and `and` |
| [../on-stop/nest-inside-an-if](../on-stop/nest-inside-an-if.kav) | nest | positive | inside an `if` |
| [../on-stop/chain-let-go-then-ask](../on-stop/chain-let-go-then-ask.kav) | chain | positive | asked after `done` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | in a lambda `filter` calls |
| [places-in-a-helper-given-the-hold](places-in-a-helper-given-the-hold.kav) | places | positive | in a helper given the `StopHold` |
| [mix-match-on-the-answer](mix-match-on-the-answer.kav) | mix | positive | a `match` on `true` and `false` |
| [edges-asked-a-thousand-times](edges-asked-a-thousand-times.kav) | edges | positive | a thousand calls, all `false` |
| [../on-stop/edges-two-holds-at-once](../on-stop/edges-two-holds-at-once.kav) | edges | positive | two holds, each asked |
| [misuse-an-argument](misuse-an-argument.kav) | misuse | negative | an argument given |
| [misuse-kept-as-an-int](misuse-kept-as-an-int.kav) | misuse | negative | its `Bool` kept in an `Int` |
| n/a | fails | | it never fails |
| [recipes-stop-between-files](recipes-stop-between-files.kav) | recipes | positive | an upload checks for a stop before each file |
| [recipes-retry-until-connected](recipes-retry-until-connected.kav) | recipes | positive | retries until connected or a stop is asked |
| n/a | stages | | it needs no capability and has no contract, so nothing differs by stage; a case can't send a stop signal |
