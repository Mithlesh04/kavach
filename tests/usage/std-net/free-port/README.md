# std.net.free_port

`net.free_port() -> Int ! NetError` gives a TCP port nothing listens on now, chosen by the system. Another program may take it before this one listens; a server that can should listen at port 0 instead. So no case listens on the port it gives: each holds a listener at `127.0.0.1:0` and checks what it gives against that port. It needs `Net`. See [spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-port-in-range](basic-a-port-in-range.kav) | basic | positive | a port from 1 to 65535 |
| n/a | forms | | not required for a function |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| [types.matrix.toml](../types.matrix.toml) | types | positive, 3 combinations | gives an `Int`, kept with its type written, as an optional and in a list: combinations `func=free_port` |
| [nest-inside-a-contains-call](nest-inside-a-contains-call.kav) | nest | positive | inside `contains` on a list holding a held port: not in it |
| [chain-not-the-held-port](chain-not-the-held-port.kav) | chain | positive | into a template, then `ends_with` on a held listener's address: never its port |
| [places.matrix.toml](../places.matrix.toml) | places | positive, 5 combinations | in a function with `uses Net`, a spawned task, a lambda, a `match` arm and a `for` loop: combinations `func=free_port` |
| [places-in-a-test.cases.toml](../places-in-a-test.cases.toml) | places | positive, 1 row | in a `test` block given `uses Net`: row `std.net.free_port` |
| [mix-with-list-methods.cases.toml](../mix-with-list-methods.cases.toml) | mix | positive, 1 row | in a lambda given to `all`: row `std.net.free_port` |
| [mix-a-plan-record-on-the-fake-network.cases.toml](../mix-a-plan-record-on-the-fake-network.cases.toml) | mix | positive, 1 row | in a `test` block given `Net = fake`, with an address from a record with a default and an optional field: row `std.net.free_port` |
| n/a | edges | | it takes nothing, and the spec fixes no value beyond its range (basic) |
| [conformance: system-programs-ports-and-users](../../../conformance/14-standard-library/system-programs-ports-and-users.kav) | basic | positive | free, then listed once listened on |
| n/a | fails | | the spec names no failure a case could bring about on a real machine; its one failure, under `with Net = fake` (11.5), is the stages row below |
| [conformance: system-free-port-needs-net](../../../conformance/14-standard-library/system-free-port-needs-net.kav) | misuse | negative | a `pub fn` without `uses Net` |
| [misuse-a-port-to-check](misuse-a-port-to-check.kav) | misuse | negative | a port passed to it |
| [misuse-used-without-try](misuse-used-without-try.kav) | misuse | negative | its error not handled |
| [recipes-fall-back-from-a-busy-port](recipes-fall-back-from-a-busy-port.kav) | recipes | positive | keep the usual port, or pick a free one, when the usual one is held |
| [recipes-ports-for-three-helpers](recipes-ports-for-three-helpers.kav) | recipes | positive | a free port for each of three helpers, checked in range |
| [recipes-a-fallback-port-on-the-fake-network](recipes-a-fallback-port-on-the-fake-network.kav) | recipes | positive | a default port when `free_port` fails, tested on the fake network |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.free_port` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
| [stages-fake-network-gives-no-port.cases.toml](../stages-fake-network-gives-no-port.cases.toml), row `std.net.free_port` | stages | positive | under `with Net = fake` it fails (11.5) |
