# std.system.events

`system.events(send: Sender<SystemEvent>) ! SystemError` puts each change on the machine into `send`, in the order the system tells them, until its task is cancelled. A `test` block that says `with System = fake(events: [...])` gets those events, then the channel closes and `system.events` returns. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#events)).

Cases use the fake, so the real machine is never listened to, except the macOS failure, which listens to nothing.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-battery-switches](basic-count-battery-switches.kav) | basic | positive | counts `OnBattery` from a script |
| n/a | inputs | | the only argument is the sender; its capacity is the edge case |
| [nest-last-battery-level](nest-last-battery-level.kav) | nest | positive | a field taken out in a `match` arm |
| [chain-mounted-paths](chain-mounted-paths.kav) | chain | positive | gathered, filtered and counted |
| [edges-capacity-one-loses-nothing](edges-capacity-one-loses-nothing.kav) | edges | positive | capacity 1 loses no event |
| [fails-not-on-macos](fails-not-on-macos.kav) | fails | failure | macOS: `Failed`, and the channel closes |
| [misuse-sender-of-events](misuse-sender-of-events.kav) | misuse | negative | a `Sender<String>` |
| [recipes-pause-backup-on-battery](recipes-pause-backup-on-battery.kav) | recipes | positive | a backup pauses on battery and resumes when plugged in |
| [conformance: system-events-come-in-the-order-scripted](../../../conformance/14-standard-library/system-events-come-in-the-order-scripted.kav) | basic | positive | the script in order; no script, no events |
| [conformance: system-events-stop-when-cancelled](../../../conformance/14-standard-library/system-events-stop-when-cancelled.kav) | basic | positive | it stops when its task is cancelled |
| [conformance: system-events-need-system](../../../conformance/14-standard-library/system-events-need-system.kav) | misuse | negative | it needs `uses System` |
| [stages-generated-test-hears-nothing](stages-generated-test-hears-nothing.kav) | stages | positive | Run for real, system.events listens until its task is cancelled; in a generated test nothing changes, so it closes the channel at once and the count is 0. |
