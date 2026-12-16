# 0297. Today is the local date

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** spec [14.4](../spec/14-standard-library/04-time.md), and [0058](0058-dates-in-std-time.md) and [0196](0196-reading-the-machines-zone.md), where `today()` was in UTC

## Context

`time.today()` gave the date in UTC. At 2 in the morning in Tokyo it still said yesterday, and so did every log file's name, birthday and due date made from it. `time.local_zone()` (0196) came later, so the local date could be had, but the plain name gave the surprising one. Python's `date.today()`, JavaScript's `Date`, Java's `LocalDate.now()` and Swift's `Calendar` give the local date.

## Decision

1. `time.today()` is the date the clocks in the machine's zone show: `time.local_zone().at(time.now_ms()).date`.
2. The date in UTC is `time.now().date`. There is no new function: `now()` stays in UTC, and its doc comment and the spec say so.
3. The date somewhere else is `zone.at(time.now_ms()).date`.
4. A test's clock is still in `UTC` unless the test gives a zone: `time.freeze(ms, zone: z)`. Tests never read the machine's zone.

## Consequences

- A program that used `today()` for a UTC date writes `time.now().date`.
- `today()` depends on where the program runs, as `local_zone()` does, and needs no capability, as both didn't before.
- `today()` and `now().date` can differ by a day. The spec shows them side by side.
- A durable handler run again after a crash, and a recorded run replayed, read the zone again (an open question in 14.4).

## Alternatives considered

- **Keep UTC:** the same date on every machine, and the wrong one for every person far from Greenwich for part of each day.
- **`now()` local too:** a `DateTime` has no zone, so a local one saved or sent elsewhere means another moment.
- **`today(zone: Zone)` or `utc_today()`:** a second way to write what `zone.at(…).date` and `now().date` already say.
