# std.cli.StopHold.done

`hold.done()` lets go of the hold from `cli.on_stop`: once no hold is left after a stop was asked, the program ends ([spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md), [5.8](../../../../docs/spec/05-errors.md)). A case can't send its program a stop signal, so every case here runs with no stop asked, and the program goes on after `done`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-let-go](basic-let-go.kav) | basic | positive | a hold taken and let go |
| n/a | forms | | one form, a method with no argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs, types | | it takes no argument and gives nothing |
| n/a | nest | | it gives nothing to use inside an expression |
| [../on-stop/chain-let-go-then-ask](../on-stop/chain-let-go-then-ask.kav) | chain | positive | `done`, then `asked` |
| [places-in-a-helper](places-in-a-helper.kav) | places | positive | in a helper given the `StopHold` |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | in the blocks of `match` arms |
| [mix-let-go-on-every-path](mix-let-go-on-every-path.kav) | mix | positive | before `fail` and at the end of a function that can fail |
| [edges-work-goes-on-after-done](edges-work-goes-on-after-done.kav) | edges | positive | with no stop asked, the program runs on after `done` |
| [edges-a-new-hold-after-letting-go](edges-a-new-hold-after-letting-go.kav) | edges | positive | a second hold after the first is let go |
| [../on-stop/edges-two-holds-at-once](../on-stop/edges-two-holds-at-once.kav) | edges | positive | two holds, both let go |
| not written | edges | | `done` called twice on one hold: the spec doesn't say what it does |
| [misuse-an-argument](misuse-an-argument.kav) | misuse | negative | an argument given |
| [misuse-its-value-used](misuse-its-value-used.kav) | misuse | negative | its value kept, where it gives none |
| n/a | fails | | it never fails |
| [recipes-a-hold-per-order](recipes-a-hold-per-order.kav) | recipes | positive | a short hold around saving each order |
| [recipes-hold-around-a-file-write](recipes-hold-around-a-file-write.kav) | recipes | positive | a hold only while a state file is written |
| n/a | stages | | it needs no capability and has no contract, so nothing differs by stage; a case can't send a stop signal |
