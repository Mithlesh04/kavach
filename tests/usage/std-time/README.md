# std-time

Usage cases for `std.time`: durations, dates, times of day, moments, zones, patterns and the frozen clock of tests. Spec [14.4](../../../docs/spec/14-standard-library/04-time.md). No case reads the real clock: dates and moments are written in the code, and the clock is read only after `time.freeze`, in a `test` block.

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
| [days-in-month](days-in-month/README.md) | `std.time.days_in_month` | a month's length |
| [is-leap-year](is-leap-year/README.md) | `std.time.is_leap_year` | the Gregorian leap-year rule |
| [freeze](freeze/README.md) | `std.time.freeze` | the frozen clock in tests |

## Not covered yet

- `now_ms`, `monotonic_ms`, `monotonic_ns`, `today` and `now` outside a test: their results depend on the real clock. They are used under `time.freeze` only.
- `sleep`, `sleep_ms`, `sleep_ns`, `every`, `every_ms` and `after` as items of their own: they wait on the real clock outside a test. `sleep` and `now_ms` appear in [freeze](freeze/README.md) cases.
- `parse_datetime`, `z.moment`, `z.resolve`, `z.format` and `time.zone_offset` as items of their own: they appear only in other items' cases (`z.moment`, `z.format` in [zone](zone/README.md)) and conformance tests so far.
- `days_in_month` with a month outside 1 to 12: the spec doesn't say whether it is a `require`.
