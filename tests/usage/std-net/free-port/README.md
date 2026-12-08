# std.net.free_port

`net.free_port() -> Int ! NetError` gives a TCP port nothing listens on now, chosen by the system. Another program may take it before this one listens; a server that can should listen at port 0 instead. It needs `Net`. See [spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-port-in-range](basic-a-port-in-range.kav) | basic | positive | a port from 1 to 65535 |
| n/a | forms | | not required for a function |
| n/a | inputs | | it takes no arguments |
| [nest-is-free-of-a-free-port](nest-is-free-of-a-free-port.kav) | nest | positive | inside `net.is_free` |
| [chain-listen-on-the-port-given](chain-listen-on-the-port-given.kav) | chain | positive | listen on it, the address names it |
| n/a | edges | | it takes nothing, and the spec fixes no value beyond its range (basic) |
| [conformance: system-programs-ports-and-users](../../../conformance/14-standard-library/system-programs-ports-and-users.kav) | basic | positive | free, then listed once listened on |
| [conformance: system-free-port-needs-net](../../../conformance/14-standard-library/system-free-port-needs-net.kav) | misuse | negative | a `pub fn` without `uses Net` |
| [misuse-a-port-to-check](misuse-a-port-to-check.kav) | misuse | negative | a port passed to it |
| [misuse-used-without-try](misuse-used-without-try.kav) | misuse | negative | its error not handled |
| [recipes-fall-back-from-a-busy-port](recipes-fall-back-from-a-busy-port.kav) | recipes | positive | keep the usual port, or take a free one |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.free_port` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
| [stages-fake-network-gives-no-port.cases.toml](../stages-fake-network-gives-no-port.cases.toml), row `std.net.free_port` | stages | positive | under `with Net = fake` it fails (11.5) |
