# std.system.free_port

`system.free_port(port, force: false) -> [Int] ! SystemError` ends every program listening on `port` and gives their pids; a port nobody holds gives `[]`. It needs `System.critical.write` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)).

Cases never end a program: each asks only for a port `net.free_port()` just found free, so the list is empty. (`net.free_port` is in the `std-net` group.)

| Case | Category | Check | About |
|---|---|---|---|
| [basic-nobody-holds-the-port](basic-nobody-holds-the-port.kav) | basic | positive | a free port gives `[]` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | `force` left out, `false` and `true` |
| n/a | nest | | a port held by a program would be ended: only the empty answer is safe, and basic shows it |
| n/a | chain | | the only safe answer is `[]` |
| n/a | edges | | a held port would end a program; a port another user holds (`Denied`) can't be set up safely |
| [misuse-read-is-not-write](misuse-read-is-not-write.kav) | misuse | negative | `System.critical.read` doesn't cover it |
| [misuse-port-is-a-number](misuse-port-is-a-number.kav) | misuse | negative | a port given as text |
| [recipes-clear-the-port-then-listen](recipes-clear-the-port-then-listen.kav) | recipes | positive | free the port, then listen on it |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.free_port` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
