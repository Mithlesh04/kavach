# std.system.free_port

`system.free_port(port, force: false) -> [Int] ! SystemError` ends every program listening on `port` and gives their pids; a port nobody holds gives `[]`. It needs `System.critical.write` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)).

Cases never run `free_port`: they are only checked, as a port found free can be taken by another program before the call, which would then end it. (`net.free_port` is in the `std-net` group.)

| Case | Category | Check | About |
|---|---|---|---|
| [basic-nobody-holds-the-port](basic-nobody-holds-the-port.kav) | basic | positive | checked only |
| [forms-check-only.cases.toml](../forms-check-only.cases.toml) | forms | positive, 1 row | every argument by name, checked only: row `free_port` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | `force` left out, `false` and `true`, checked only |
| n/a | types | | it takes plain values of fixed types; it has no type parameter |
| n/a | nest | | a port held by a program would be ended: only the empty answer is safe, and basic shows it |
| n/a | chain | | the only safe answer is `[]` |
| [places-check-only.cases.toml](../places-check-only.cases.toml) | places | positive, 1 row | in a helper that lists `System.critical.write`, checked only: row `free_port` |
| [mix-check-only.cases.toml](../mix-check-only.cases.toml) | mix | positive, 1 row | with a `for` loop, an `if` or a `match` on its error, checked only: row `free_port` |
| n/a | edges | | a held port would end a program; a port another user holds (`Denied`) can't be set up safely |
| [misuse-read-is-not-write](misuse-read-is-not-write.kav) | misuse | negative | `System.critical.read` doesn't cover it |
| [misuse-port-is-a-number](misuse-port-is-a-number.kav) | misuse | negative | a port given as text |
| n/a | fails | | it fails only when it tries to change the machine, which no case does; refused under tests: conformance `tests-cant-change-the-machine` |
| [recipes-clear-the-port-then-listen](recipes-clear-the-port-then-listen.kav) | recipes | positive | free the port, then listen on it, checked only |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.free_port` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
