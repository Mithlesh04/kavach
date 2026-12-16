# std.net.UdpSocket.join_multicast

`sock.join_multicast(group) ! NetError` makes a UDP socket receive the datagrams sent to the multicast group `group`, an IPv4 address from `224.0.0.0` to `239.255.255.255` or an IPv6 one in `ff00::/8`, written without a port. It is joined on the system's default network interface. Text that is no such address fails with `Failed(address: group, reason: "not a multicast group")` before the system is asked. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md#socket-options).

Every case binds its socket at `127.0.0.1:0`, an IPv4 address, as an IPv4 group needs. No case sends to a group or waits for a datagram from one: what reaches a group depends on the machine's network.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-join-a-group](basic-join-a-group.kav) | basic | positive | join one IPv4 group |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the group as a variable, a list item and a template |
| n/a | types | | it takes a `String`; a number is a misuse case |
| n/a | nest | | it gives no value |
| n/a | chain | | it gives no value |
| n/a | places | | the same as any call that needs `Net` |
| [mix-errors-matched-in-catch-arms.cases.toml](../mix-errors-matched-in-catch-arms.cases.toml) | mix | failure, 1 row | the `NetError` told by a `match` in `catch` arms, one `Failed` arm with a guard on the reason: row `std.net.UdpSocket.join_multicast` |
| [mix-groups-from-settings-records.cases.toml](../mix-groups-from-settings-records.cases.toml) | mix | failure, 1 row | in a `for` loop over settings records with a default and an optional field, `continue` and a `catch` arm: row `std.net.UdpSocket.join_multicast` |
| [edges-the-highest-group](edges-the-highest-group.kav) | edges | positive | `239.255.255.255` |
| [edges-just-outside-the-range.cases.toml](edges-just-outside-the-range.cases.toml) | edges | failure, 2 rows | one below and one above the range |
| [conformance: net-udp-sockets-join-and-leave-multicast-groups](../../../conformance/14-standard-library/net-udp-sockets-join-and-leave-multicast-groups.kav) | basic | conformance | join, then leave |
| [fails-not-a-group.cases.toml](fails-not-a-group.cases.toml) | fails | failure, 5 rows | empty text, a name, a private address, a plain IPv6 address, a network |
| [conformance: net-joining-an-address-that-is-no-group-fails](../../../conformance/14-standard-library/net-joining-an-address-that-is-no-group-fails.kav) | fails | conformance | a loopback address and a group with a port |
| [fails-a-group-of-the-other-family](fails-a-group-of-the-other-family.kav) | fails | positive | an IPv6 group on an IPv4 socket |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [misuse-the-group-as-a-number](misuse-the-group-as-a-number.kav) | misuse | negative | a number for the group |
| [recipes-join-the-groups-in-settings](recipes-join-the-groups-in-settings.kav) | recipes | positive | join every group in the settings, report the rest |
| [recipes-skip-groups-of-the-other-family](recipes-skip-groups-of-the-other-family.kav) | recipes | positive | IPv6 groups skipped on an IPv4 socket |
| [recipes-groups-from-json-settings](recipes-groups-from-json-settings.kav) | recipes | positive | groups read from JSON, the entries that aren't groups counted |
| n/a | stages | | `bind` fails on the fake network of `kavach test` (11.5), so no socket reaches `join_multicast` there; [stages-fake-network-refuses.cases.toml](../stages-fake-network-refuses.cases.toml) has `bind` |
