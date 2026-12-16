# std.net.UdpSocket.leave_multicast

`sock.leave_multicast(group) ! NetError` stops a UDP socket receiving the datagrams of the multicast group `group`. Text that is no multicast address fails with `Failed(address: group, reason: "not a multicast group")` before the system is asked, as for `join_multicast`. Closing the socket leaves its groups too. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md#socket-options).

Every case binds its socket at `127.0.0.1:0`. Leaving a group the socket never joined is left out: the spec doesn't say what it does.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-join-then-leave](basic-join-then-leave.kav) | basic | positive | join a group, then leave it |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | the group is taken as `join_multicast` takes it, shown in [join-multicast](../join-multicast/README.md) |
| n/a | types | | it takes a `String`, as `join_multicast` does |
| n/a | nest | | it gives no value |
| n/a | chain | | it gives no value |
| [places-a-task-that-listens-for-a-while](places-a-task-that-listens-for-a-while.kav) | places | positive | in a task given a copy of the socket |
| [mix-errors-matched-in-catch-arms.cases.toml](../mix-errors-matched-in-catch-arms.cases.toml) | mix | failure, 1 row | the `NetError` told by a `match` in `catch` arms, one `Failed` arm with a guard on the reason: row `std.net.UdpSocket.leave_multicast` |
| [mix-groups-from-settings-records.cases.toml](../mix-groups-from-settings-records.cases.toml) | mix | failure, 1 row | in a `for` loop over settings records with a default and an optional field, `continue` and a `catch` arm: row `std.net.UdpSocket.leave_multicast` |
| n/a | edges | | the range's edges are checked as `join_multicast` checks them, shown in [join-multicast](../join-multicast/README.md) |
| [edges-a-group-never-joined](edges-a-group-never-joined.kav) | edges | positive | a group never joined, or left twice |
| [fails-not-a-group.cases.toml](fails-not-a-group.cases.toml) | fails | failure, 3 rows | a private address, a word, a group with a port |
| [conformance: net-joining-an-address-that-is-no-group-fails](../../../conformance/14-standard-library/net-joining-an-address-that-is-no-group-fails.kav) | fails | conformance | a loopback IPv6 address |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [recipes-leave-every-group-on-the-way-out](recipes-leave-every-group-on-the-way-out.kav) | recipes | positive | leave the groups joined, in order |
| [recipes-switch-channels](recipes-switch-channels.kav) | recipes | positive | leave one group and join the next to change channel |
| [recipes-report-what-could-not-be-left](recipes-report-what-could-not-be-left.kav) | recipes | positive | the error of an entry that is no group printed, the rest left |
| n/a | stages | | `bind` fails on the fake network of `kavach test` (11.5), so no socket reaches `leave_multicast` there |
