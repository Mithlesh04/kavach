# std.system.ports

`system.ports() -> [PortUse]` lists each port in use: `PortUse(protocol:, address:, port:, state:, pid:, program:)`, `protocol` `"tcp"` or `"udp"`, `state` `"listen"`, `"established"` or another (`""` for UDP). It needs `System.critical.read` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)). The programs holding ports are private, so cases print only a check of the list's shape.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-listening-ports](basic-listening-ports.kav) | basic | positive | the listening ones are a part of the list |
| n/a | inputs | | it takes no arguments |
| n/a | nest | | the list is private: a case may not print or combine it |
| n/a | chain | | the list is private: a case may not print or combine it |
| n/a | edges | | no argument to push to an edge |
| [misuse-no-uses-clause](misuse-no-uses-clause.kav) | misuse | negative | `uses System` doesn't cover it |
| [recipes-who-holds-a-port](recipes-who-holds-a-port.kav) | recipes | positive | which program listens on a port, on ports written in the case |
| [conformance: system-ports-are-tcp-or-udp](../../../conformance/14-standard-library/system-ports-are-tcp-or-udp.kav) | basic | positive | each port is TCP or UDP |
| [conformance: system-programs-ports-and-users](../../../conformance/14-standard-library/system-programs-ports-and-users.kav) | basic | positive | a port this program listens on is listed |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.ports` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
