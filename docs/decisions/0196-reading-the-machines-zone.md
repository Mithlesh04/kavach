# 0196. Reading the machine's own time zone

- **Status:** Accepted (a maintainer's choice, 2026-12-08)
- **Date:** 2026-12-08
- **Changes:** spec 14.4 ("The machine's zone"), 14.30 ("Languages and region"), 8.1, 11.5; amends [decision 0064](0064-time-zones-through-jiff.md), which said Kavach never reads the machine's own zone
- **Changed 2026-12-16** by [0297](0297-today-is-the-local-date.md): `time.today()` reads the machine's zone, and `time.freeze(ms, zone: z)` gives a test's clock one.

## Context

[Decision 0064](0064-time-zones-through-jiff.md) chose that Kavach never reads the machine's own zone: a program names the zone it means, so it runs the same on every machine.

A desktop program has to show times as the person's clocks show them: a chat's messages, a calendar, a file's date. The UI framework's asks (to-do step 7 item 2, ask 42) need the machine's zone, and the person's languages and region, so text can be shown in their language. Today a program can't learn any of them. It can only ask the person, who already told the system.

## Decision

- **`time.local_zone() -> Zone`** gives the zone the machine is set to. `TZ` comes first, on every system, when it names a zone of the database. Then Linux and macOS read the zone `/etc/localtime` links to, then the name in `/etc/timezone`. Windows reads its own setting, turned into the IANA name by `jiff`'s `tz-system` feature with the Unicode CLDR's table. A name the database lacks is passed over; with none left the zone is `UTC`, so the call never fails.
- **What stays from 0064:** a program still names the zone it means everywhere else; `time.zone(name)` and the rules through `jiff` don't change. The local zone is asked for by name, `local_zone`, so reading the machine is never a default.
- **Tests stay the same on every machine.** On a fake clock (11.5) or one frozen with `time.freeze`, `local_zone()` is `UTC`, in the interpreter and native code alike. A recorded run (10.18) reads the zone again when replayed; that stays an open question in 14.4.
- **Capability: none** for the zone, as for `time.zone` and reading the clock. The zone says roughly where a person is; a maintainer chose no capability all the same (2026-12-08). The person's languages and region (`app.languages()`, `app.region()`, 14.30) need `System`: together with the machine's other details they help tell people apart.
- **No new crate.** `jiff` is already a dependency; `tz-system` needs only `windows-link`, already in the build. Linux and macOS are read in `runtime/process` without `unsafe`; Windows' languages and region are two system calls there, under [decision 0110](0110-std-system.md).

## Consequences

- A program can show times in the person's zone with one call, and a UI framework can pick its translations.
- A program that uses `local_zone()` can give different output on different machines. Its tests don't, as the fakes give `UTC`.
- `jiff`'s `tz-system` feature is now on, on Windows only.

## Alternatives considered

- **Keep 0064 as it is.** Every desktop program would ask the person for a zone the system already knows.
- **The `iana-time-zone` and `sys-locale` crates.** They do the same, but are two new dependencies for what `jiff` and a few lines already give.
- **Writing Windows' zone names into IANA's by hand.** It needs the CLDR's table of about 140 zones, kept current by us; `jiff` already carries it.
- **`local_zone()` behind `System`.** Safer for privacy, but every program that shows a time would ask for a capability that also covers the hostname and the processor.
