# std.net.is_free

`net.is_free(port) -> Bool` says whether this program could listen on `port` now. It needs `Net`. See [spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-held-port-is-not-free](basic-a-held-port-is-not-free.kav) | basic | positive | a port this program listens on |
| n/a | forms | | not required for a function |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | a held port as a variable, a call result and an expression |
| [types.matrix.toml](../types.matrix.toml) | types | positive, 3 combinations | gives a `Bool`, kept with its type written, as an optional and in a list: combinations `func=is_free` |
| [nest-inside-an-if](nest-inside-an-if.kav) | nest | positive | inside an `if` expression |
| n/a | chain | | it gives a `Bool`, which has no method to chain |
| [places.matrix.toml](../places.matrix.toml) | places | positive, 5 combinations | in a function with `uses Net`, a spawned task, a lambda, a `match` arm and a `for` loop: combinations `func=is_free` |
| [places-in-a-test.cases.toml](../places-in-a-test.cases.toml) | places | positive, 1 row | in a `test` block given `uses Net`: row `std.net.is_free` |
| [mix-with-list-methods.cases.toml](../mix-with-list-methods.cases.toml) | mix | positive, 1 row | in a lambda given to `filter`: row `std.net.is_free` |
| [mix-a-plan-record-on-the-fake-network.cases.toml](../mix-a-plan-record-on-the-fake-network.cases.toml) | mix | positive, 1 row | in a `test` block given `Net = fake`, with an address from a record with a default and an optional field: row `std.net.is_free` |
| n/a | edges | | a port is free again once its listener closes, but another program may take it first (14.25), so no case asks about a port it doesn't hold |
| n/a | fails | | it gives a `Bool`, with no error; the spec gives it no failure (under `with Net = fake` it gives `false`: the stages row below) |
| [misuse-port-as-text](misuse-port-as-text.kav) | misuse | negative | the port as text |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` without `uses Net` |
| [recipes-refuse-a-second-copy](recipes-refuse-a-second-copy.kav) | recipes | positive | a second copy sees the port the first holds taken |
| [recipes-fall-back-when-both-are-taken](recipes-fall-back-when-both-are-taken.kav) | recipes | positive | both usual ports held, so a free one is picked |
| [recipes-a-startup-check-on-the-fake-network](recipes-a-startup-check-on-the-fake-network.kav) | recipes | positive | a startup check, and a test on the fake network, where no port is free |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.is_free` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
| [stages-fake-network-gives-no-port.cases.toml](../stages-fake-network-gives-no-port.cases.toml), row `std.net.is_free` | stages | positive | under `with Net = fake` it gives `false` (11.5) |
