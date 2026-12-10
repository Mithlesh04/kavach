# std-time

Usage cases for `std.time`: durations, dates, times of day, moments, zones, patterns and the frozen clock of tests. Spec [14.4](../../../docs/spec/14-standard-library/04-time.md). No case reads the real clock: dates and moments are written in the code, and the clock is read only after `time.freeze`, in a `test` block. The machine's zone (`local_zone`) is set with `TZ` in each case that prints it; the cases that pass `TZ` over print only what holds on every machine.

| Folder | Item | About |
|---|---|---|
| [duration](duration/README.md) | `std.time.Duration` | `n.ms` to `n.days`, and their arithmetic |
| [date](date/README.md) | `std.time.Date` | making a date; impossible dates panic |
| [add-days](add-days/README.md) | `std.time.Date.add_days` | days later or earlier |
| [add-months](add-months/README.md) | `std.time.Date.add_months` | months later or earlier, clamped to the month's last day |
| [days-until](days-until/README.md) | `std.time.Date.days_until` | days between two dates |
| [weekday](weekday/README.md) | `std.time.Date.weekday` | the day of the week |
| [format](format/README.md) | `std.time.DateTime.format` | writing with a pattern |
| [parse-date](parse-date/README.md) | `std.time.parse_date` | reading a date |
| [parse-time](parse-time/README.md) | `std.time.parse_time` | reading a time of day |
| [parse-moment](parse-moment/README.md) | `std.time.parse_moment` | reading a moment with its offset |
| [utc](utc/README.md) | `std.time.utc` | a moment as a date and time in UTC |
| [zone](zone/README.md) | `std.time.zone` | named zones and fixed offsets |
| [local-zone](local-zone/README.md) | `std.time.local_zone` | the zone the machine is set to, named by `TZ` in every case that prints it |
| [days-in-month](days-in-month/README.md) | `std.time.days_in_month` | a month's length |
| [is-leap-year](is-leap-year/README.md) | `std.time.is_leap_year` | the Gregorian leap-year rule |
| [freeze](freeze/README.md) | `std.time.freeze` | the frozen clock in tests |
| [parse-period](parse-period/README.md) | `std.time.parse_period` | reading a period as ISO 8601 text |
| [monotonic-ns](monotonic-ns/README.md) | `std.time.monotonic_ns` | nanoseconds from the clock that never jumps |
| [sleep-ns](sleep-ns/README.md) | `std.time.sleep_ns` | a wait in nanoseconds |
| [sleep-ms](sleep-ms/README.md) | `std.time.sleep_ms` | a wait in milliseconds |
| [sleep](sleep/README.md) | `std.time.sleep` | a wait for a `Duration` |
| [now-ms](now-ms/README.md) | `std.time.now_ms` | the moment now, read on a frozen clock |
| [today](today/README.md) | `std.time.today` | today's date in UTC, read on a frozen clock |
| [monotonic-ms](monotonic-ms/README.md) | `std.time.monotonic_ms` | milliseconds from the clock that never goes back |
| [iso](iso/README.md) | `std.time.Date.iso` | a date as ISO 8601 text |
| [every-ms](every-ms/README.md) | `std.time.every_ms` | a round every few milliseconds |
| [zone-offset](zone-offset/README.md) | `std.time.zone_offset` | a named zone's offset, in seconds |
| [zone-resolve](zone-resolve/README.md) | `std.time.Zone.resolve` | which moments show a time of day |
| [zone-format](zone-format/README.md) | `std.time.Zone.format` | a moment written with a pattern, on a zone's clocks |
| [zone-moment](zone-moment/README.md) | `std.time.Zone.moment` | the moment a zone's clocks show a time of day |
| [parse-datetime](parse-datetime/README.md) | `std.time.parse_datetime` | reading a date and time of day |

## Not covered yet

- `now` as an item of its own. `now_ms`, `today` and `now` outside a test: their results depend on the real clock, so the `now-ms` and `today` folders read them under `time.freeze` or in an example only. `monotonic_ms` and `monotonic_ns` have their own folders: outside a test their cases print only comparisons (`Needs: clock`).
- `every` and `after` as items of their own: they wait on the real clock outside a test. `every` and `after` appear in [freeze](freeze/README.md) cases, on the frozen clock. `sleep`, `sleep_ms`, `sleep_ns` and `every_ms` have their own folders, with short waits (`Needs: clock`).