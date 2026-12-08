# std.net.is_free

`net.is_free(port) -> Bool` says whether this program could listen on `port` now. It needs `Net`. See [spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-held-port-is-not-free](basic-a-held-port-is-not-free.kav) | basic | positive | a port this program listens on |
| n/a | forms | | not required for a function |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the port as a variable, a call result and an expression |
| [nest-inside-an-if](nest-inside-an-if.kav) | nest | positive | inside an `if` expression |
| n/a | chain | | it gives a `Bool`, which has no method to chain |
| [edges-free-again-after-close](edges-free-again-after-close.kav) | edges | positive | free again once the listener closes |
| [misuse-port-as-text](misuse-port-as-text.kav) | misuse | negative | the port as text |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` without `uses Net` |
| [recipes-refuse-a-second-copy](recipes-refuse-a-second-copy.kav) | recipes | positive | a second copy sees its port taken |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.is_free` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
| [stages-fake-network-gives-no-port.cases.toml](../stages-fake-network-gives-no-port.cases.toml), row `std.net.is_free` | stages | positive | under `with Net = fake` it gives `false` (11.5) |
