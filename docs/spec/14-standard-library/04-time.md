# 14.4 std.time

| Function | Gives |
|---|---|
| `time.now_ms() -> Int` | Milliseconds since 1970-01-01 UTC |
| `time.monotonic_ms() -> Int` | Milliseconds from a clock that never goes back; use it to measure durations |
| `time.sleep_ms(ms)` | Waits `ms` milliseconds |
| `time.sleep(d)` | Waits for the `Duration` `d` |
| `time.monotonic_ns() -> Int` | Nanoseconds from an unspecified start, from the clock that never jumps: for timing a frame or a piece of work. Reading it needs no capability, as `monotonic_ms` |
| `time.sleep_ns(ns)` | Waits `ns` nanoseconds, as precisely as the machine can: the system sleeps until a millisecond before, and the program spins out the rest, for a game's frame pacing |
| `time.every_ms(ms)` | An interval: a `for` loop over it runs a round every `ms` milliseconds, counting `0, 1, 2, …`, until the loop ends with `break` or `return` |
| `time.every(d)` | The same, every `Duration` `d` |
| `time.after(d, f)` | A `Task` (9.1) that waits for `d` and then calls `f`; like any task, it belongs to the function that called `time.after`, and is cancelled when that function returns (9.2) |

```kavach
use std.time

for tick in time.every_ms(1_000) {
    print(`tick {tick}`)
    if tick == 4 {
        break
    }
}
```

The first round starts `ms` after the loop begins, and each later one `ms` after the one before started; if a round takes longer, the next one starts at once (rounds are never skipped or run twice to catch up).

A **`Duration`** is a length of time: a record with one field, `ms`, its milliseconds. A whole number followed by a unit makes one:

| Written | Is |
|---|---|
| `n.ms` | `n` milliseconds |
| `n.seconds` | `n * 1_000` ms |
| `n.minutes` | `n * 60_000` ms |
| `n.hours` | `n * 3_600_000` ms |
| `n.days` | `n * 86_400_000` ms |

```kavach
use std.time

time.sleep(200.ms)
const backup = 2.days
print(backup.ms)          // 172800000
const page = try fetch.wait().timeout(5.seconds)   // 9.6
```

`n` is any `Int` expression (`retries.seconds`); one too large for the unit overflows like any `Int` arithmetic. Any other name after a whole number is a compile error that lists these units: there is no `2.months` or `1.years`, since months and years have no fixed length. A fraction before a unit is one too (`literal`, 13.6): write `1500.ms`, not `1.5.seconds`. Every program has `Duration`, like `Json`.

Durations add, subtract, scale by a whole number and compare, through the operator interfaces (2.16): `Duration` is `Add`, `Sub`, `Mul<Int>` and `Comparable`. `a - b` is below 0 when `b` is longer. Their `require`s (7) keep each duration, and a product, within ±10^15 ms (about 31,700 years), so they never overflow.

```kavach
const limit = 2.seconds + 500.ms     // 2500 ms
let left = 1.minutes - limit         // 57500 ms
left += 10.seconds
print(250.ms * 4 == 1.seconds)       // true
print(limit < 3.seconds)             // true
```

When the numbers are known while compiling (1.8), arithmetic that breaks those `require`s, and a unit whose milliseconds don't fit in an `Int`, would always fail, so they are compile errors (`always-fails`, 7.7). Worked out while running, they panic.

```kavach
const far = 1.seconds * 1_000_000_000_001     // error: always-fails: past 10^15 ms
const huge = 200_000_000_000_000.days         // error: always-fails: doesn't fit in an Int
```

## Dates and times of day

Reading the clock (`now_ms`, `monotonic_ms`, `today`, `now`) needs no capability: it changes nothing outside the program. A generated case and an example get a fake clock (11.5, 7.6); a `test` block reads the real one unless it is given `with Clock = fake` (11.8) or freezes it (below). Waiting (`sleep`, `every`, `after`) needs `Clock` (8.1). A contract may not read the clock, since its answer would change from run to run ([decision 0058](../../decisions/0058-dates-in-std-time.md)).

| Type | Is |
|---|---|
| `Date` | A day of the calendar, with no time and no zone: `year`, `month` (1 to 12), `day` (1 to the month's last) |
| `Time` | A time of day, with no date and no zone: `hour` (0 to 23), `minute`, `second`, `ms` |
| `DateTime` | A `date` and a `time`, with no zone: what a calendar and a wall clock show |
| `Weekday` | `Monday` to `Sunday` |
| `Period` | Months, days and a `Duration`: a length of calendar time, such as a month of a subscription (see "Periods") |

A **moment** is a number of milliseconds since 1970-01-01 UTC, as `time.now_ms()` gives it. A `DateTime` is not a moment: it has no zone, so the two can't be mixed by accident. `time.utc(ms)` gives the `DateTime` a moment is in UTC, and `dt.utc_ms()` the moment back.

| Function or method | Gives |
|---|---|
| `time.today()` | Today's `Date` where the program runs, as the clocks in the machine's zone show it (see "Today, here and elsewhere") |
| `time.now()` | The `DateTime` now in UTC, whatever zone the machine is set to |
| `time.utc(ms)`, `dt.utc_ms()` | A moment as a `DateTime` in UTC, and back |
| `time.parse_date(text)` | The `Date` of `2026-11-04`; fails with `Invalid(text)` for anything else, an impossible date (`2026-02-30`) too |
| `time.is_leap_year(year)`, `time.days_in_month(year, month)` | As their names say. `days_in_month` has `require month >= 1 and month <= 12`: a month outside it panics, and one known while compiling is a compile error (7.7): `time.days_in_month(2026, 13)` |
| `d.weekday()` | Its `Weekday` |
| `d.add_days(n)`, `d.add_months(n)` | The date `n` days or months later (earlier for a negative `n`); a month too short for the day gives its last day: January 31 and one month is February 28 or 29 |
| `d.days_until(other)` | Days from `d` to `other`, negative when `other` comes first |
| `a < b`, `days.sort()`, `days.max()` | The order of dates, times of day and date-times: the earlier is the smaller (below) |
| `d.iso()`, `t.iso()`, `dt.iso()` | `2026-11-04`, `09:05:30` (with `.250` when there are milliseconds), `2026-11-04T09:05:30` |

```kavach
use std.time

const due = time.Date(year: 2024, month: 1, day: 31)
print(due.add_months(1).iso())       // 2024-02-29
print(due.weekday())                 // Wednesday
print(time.utc(0).iso())             // 1970-01-01T00:00:00
const day = try time.parse_date("2026-11-04")
print(time.today().days_until(day))
```

**Order** (a maintainer, 2026-12-31). `Date`, `Time` and `DateTime` are `Comparable` (2.16), so `<` and the others, `sort`, `min`, `max` and the keys of `sort_by` take them. The earlier is the smaller, and two are equal in the order only when `==` says so. A `DateTime` compares as it is written, its date first and then its time of day, since it has no zone: to order moments of different zones, compare the moments (`zone.moment(dt)`).

```kavach
use std.time

const due = try time.parse_date("2026-11-04")
if due < time.today() { print("late") }
const days = [due, time.today()].sort()             // the earliest first
```

**Today, here and elsewhere** (a maintainer, 2026-12-16, [decision 0297](../../decisions/0297-today-is-the-local-date.md)). "Today" is a question about a place: at 02:00 in Tokyo it is still yesterday in UTC. `time.today()` answers it for the person at the machine, with the machine's zone (below). For another place, ask its clock:

```kavach
const here = time.today()                                  // the local date
const utc = time.now().date                                // the date in UTC
const tokyo = try time.zone("Asia/Tokyo")
const there = tokyo.at(time.now_ms()).date                 // the date in Tokyo
const clock = time.local_zone().at(time.now_ms())          // the local date and time of day
```

So `time.today()` and `time.now().date` can be one day apart. `now()` stays in UTC because a `DateTime` has no zone: kept in a file or compared on another machine, a local one would mean another moment. A server is often set to UTC, where both give one date; one whose users are elsewhere uses the zone of each user.

The rules that keep the usual date mistakes out:

- Months are 1 to 12, never from 0.
- The calendar is the Gregorian one for every year, with no exceptions: 1900 is not a leap year, 2000 is.
- A `Date` that can't exist can't be made: `time.Date(year: 2026, month: 2, day: 30)` breaks its invariant (7.3), and `parse_date` fails.
- Durations are measured with `monotonic_ms`, never from two readings of the wall clock, which can jump.

Waits (`sleep`, `every`, `after`, timeouts) and `monotonic_ms` use the operating system's clock that never jumps, as Rust, Go, Java and Python do: changing the clock or the time zone doesn't move them. Whether time the machine slept counts is the system's own rule: it doesn't on Linux and macOS, and it does on Windows ([decision 0062](../../decisions/0062-crashes-restarts-and-clocks.md)). In a durable agent handler a wait carries on across a restart (8.5).

`monotonic_ns` counts true nanoseconds where the processor has a counter that runs at one rate and stays in step across its cores, as x86-64 processors with an invariant time-stamp counter do: a read then costs a few nanoseconds, cheap enough to time each request of a server. The first read measures the counter against the system's clock, which takes about 10 ms. Elsewhere, and in the interpreter, it reads the system's clock: about 30 ns a read, in steps of 100 ns on Windows. Either way it never goes back, and `sleep_ns` waits on the same clock, so a wait it times is never short.

```kavach
use std.time

const start = time.monotonic_ns()
handle(request)
print(`took {time.monotonic_ns() - start} ns`)
```

There is no wait until a time of day and no cron schedule, as in the standard libraries of most languages: a job at 09:00 every day belongs to the operating system's scheduler (cron, systemd timers, Task Scheduler), which starts the program.

## Time zones

A **`Zone`** is a named time zone of the IANA database (`Asia/Tokyo`, `Europe/Berlin`, `America/New_York`, `UTC`), or a fixed offset from UTC (`+05:30`, `-08:00`), which never changes: what the clocks there show at each moment, daylight saving time included. Like reading the clock, it needs no capability.

| Function or method | Gives |
|---|---|
| `time.zone(name)` | The `Zone` named `name`, or the fixed offset `+05:30`; fails with `UnknownZone(name)` for a name the database doesn't have and for an offset that can't be (`+24:00`, `+5:30`) |
| `z.at(ms)` | The `DateTime` the clocks in `z` show at the moment `ms` |
| `z.format(ms, pattern)` | The moment `ms` as the clocks in `z` show it, written as `pattern` says, the offset too (see "Patterns") |
| `z.moment(dt)` | The moment the clocks in `z` show `dt`; a skipped or repeated time is resolved as below |
| `z.resolve(dt)` | Which moments show `dt`: `Exact(ms)`, `Skipped(earlier, later)` or `Repeated(earlier, later)`, a `Local` |
| `z.offset_seconds(ms)` | How far `z` is ahead of UTC at the moment `ms`, in seconds (negative west of Greenwich) |
| `z.iso(ms)` | The moment `ms` as the clocks in `z` show it, with the offset: `2026-11-04T14:35:30+05:30`, and `Z` for an offset of zero (see "Times as text") |
| `time.zone_offset(name, ms)` | The same for a named zone of the database, `none` for any other name: what the others are built on |
| `time.local_zone()` | The `Zone` the machine is set to (see "The machine's zone") |

```kavach
use std.time

const tokyo = try time.zone("Asia/Tokyo")
print(tokyo.at(0).iso())                     // 1970-01-01T09:00:00
const new_york = try time.zone("America/New_York")
const meeting = time.DateTime(date: time.Date(year: 2026, month: 3, day: 8), time: time.Time(hour: 2, minute: 30, second: 0, ms: 0))
print(new_york.at(new_york.moment(meeting)).iso())   // 2026-03-08T03:30:00
```

When daylight saving time starts, the clocks skip an hour, so some times of day never happen there; when it ends, they go back, so some happen twice. `z.moment(dt)` resolves them as RFC 5545 (iCalendar), Java's `java.time`, JavaScript's `Temporal` and Rust's `jiff` do by default:

- A **skipped** time moves later by the length of the gap: 02:30 on the night clocks jump from 02:00 to 03:00 is 03:30.
- A **repeated** time is its earlier moment: 01:30 on the night clocks go back from 02:00 to 01:00 is the first 01:30, still on summer time.

A program that must choose otherwise matches on `z.resolve(dt)`: `Skipped(earlier, later)` gives the moments the time would be with the offset after and before the jump (`moment` gives `later`), and `Repeated(earlier, later)` both moments it happens.

The rules of a named zone come from the IANA database, found once when the program first needs a zone ([decision 0064](../../decisions/0064-time-zones-through-jiff.md), [decision 0150](../../decisions/0150-zone-data-built-in-on-linux.md)):

| System | Where the rules come from |
|---|---|
| Linux | The system's database (the folder `TZDIR` names, or a usual one such as `/usr/share/zoneinfo`); a copy built into the program when the system has none, as in containers without `tzdata` |
| macOS | The system's database |
| Windows | A copy built into the program |

When the system has a database, every zone comes from it, and a name it lacks is unknown. `UTC` and `Etc/UTC` need no database: they are offset zero everywhere.

```kavach
use std.time

const utc = try time.zone("UTC")             // works on every machine
print(utc.iso(0))                            // 1970-01-01T00:00:00Z
```

### The machine's zone

A program names the zone it means, so it runs the same on every machine. A program that shows times to a person, as their clocks show them, asks for the machine's zone with `time.local_zone()` ([decision 0196](../../decisions/0196-reading-the-machines-zone.md)). Like `time.zone`, it needs no capability.

```kavach
use std.time

const here = time.local_zone()
print(here.name)                                  // Europe/Lisbon
print(here.format(time.now_ms(), "D MMM HH:mm"))  // 4 Nov 14:35
```

It is found each time it is called, so a program sees a change the person makes while it runs:

| System | Where the zone comes from |
|---|---|
| Every system | `TZ`, when it names a zone: `Europe/Lisbon`, `:Europe/Lisbon`, or a file in a `zoneinfo` folder (`/usr/share/zoneinfo/Europe/Lisbon`) |
| Linux, macOS | Then the zone `/etc/localtime` links to, then the name in `/etc/timezone` |
| Windows | Then the system's time zone setting, by its IANA name, which the Unicode CLDR's table gives for Windows' own name |

A name the zone database doesn't have is passed over, as is a `TZ` written as a POSIX rule (`JST-9`). With none left, the zone is `UTC`, so `local_zone` never fails.

Under `kavach test`, on a fake clock (11.5) or one frozen with `time.freeze`, the zone is `UTC`, or the one given to `time.freeze`, so a test gives the same answer on every machine.

## Times as text

`time.parse_date` and three more read the formats `iso` writes. What each gives keeps its rule: a `Time` and a `DateTime` have no zone, so their text can't have one, and a moment needs a zone, so its text must.

| Function | Reads | Gives |
|---|---|---|
| `time.parse_time(text)` | `09:05`, `09:05:30`, `09:05:30.250` | A `Time` |
| `time.parse_datetime(text)` | `2026-11-04T09:05:30`, with a time as above | A `DateTime` |
| `time.parse_moment(text)` | `2026-11-04T09:05:30Z`, `2026-11-04T14:35:30+05:30` | A moment, in milliseconds |

Each fails with `Invalid(text)`, a variant of `DateError`, for anything else, as `parse_date` and `parse_period` do.

```kavach
use std.time

const at = try time.parse_moment("2026-11-04T14:35:30+05:30")
print(at)                                    // 1793783130000
const berlin = try time.zone("Europe/Berlin")
print(berlin.iso(at))                        // 2026-11-04T10:05:30+01:00
print(try time.parse_time("09:05"))
const wall = try time.parse_datetime("2026-11-04T09:05:30")
print(wall.iso())                            // 2026-11-04T09:05:30
const none_of_it = time.parse_moment("2026-11-04T09:05:30") catch e => {
    print(`{e}`)                             // Invalid(text: "2026-11-04T09:05:30")
    return
}
```

- Numbers have exactly the digits shown: `9:05`, `+5:30` and `2026-11-4` fail, and so do signs where there should be digits (`2026-+1-04`). A year from 0 to 9999 is always 4 digits, `0001-01-01` for year 1. One before 0 or after 9999 is written as `iso` writes it, with a sign or more digits, as ISO 8601's expanded years are: `-0005-01-01`, `12345-06-07` (or `+12345-06-07`).
- A fraction of a second has 1 to 9 digits, as other systems write it. Kavach keeps milliseconds, so digits past the third are dropped, not rounded: `.1239` is 123 ms.
- A leap second (`23:59:60`) fails: a `Time` has no such second, as in Java's `java.time`.
- An offset may have seconds (`+05:21:10`): some zones' oldest offsets do, and `z.iso` writes them, so `parse_moment` reads back any moment `z.iso` wrote.

In JSON, a `Date`, `Time` and `DateTime` are this text too, with a `DateTime` in UTC (spec [2.12](../02-types/12-json.md)), and a `Period` is its own text (see "Periods").

## Patterns

A **pattern** writes a date or a time the way people or other systems want it: `4 Nov 2026`, `Wed, 04 Nov 2026 09:05:30 GMT`. Its letters are fields, from the table below; everything else is written as it is. Text in single quotes is written as it is too, letters and all (`'GMT'`, `'at'`), and `''` is one quote.

| Method or function | Gives |
|---|---|
| `d.format(pattern)`, `t.format(pattern)`, `dt.format(pattern)` | The text `pattern` makes of it |
| `z.format(ms, pattern)` | The text `pattern` makes of the moment `ms` as the clocks in the zone `z` show it, with the zone's offset at that moment |
| `time.parse_date(text, pattern)`, `time.parse_time(text, pattern)`, `time.parse_datetime(text, pattern)`, `time.parse_moment(text, pattern)` | What `text`, written that way, says; fails with `Invalid(text)` for anything else. Without a pattern they read ISO 8601, as above |

| Field | Is | Example |
|---|---|---|
| `YYYY` | The year, at least 4 digits | `2026` |
| `M`, `MM` | The month as a number; `MM` with a zero in front | `3`, `03` |
| `MMM`, `MMMM` | The month's name, short and in full | `Nov`, `November` |
| `D`, `DD` | The day of the month; `DD` with a zero in front | `4`, `04` |
| `ddd`, `dddd` | The weekday's name, short and in full | `Wed`, `Wednesday` |
| `H`, `HH` | The hour, 0 to 23; `HH` with a zero in front | `9`, `09` |
| `h`, `hh` | The hour on a 12-hour clock, 1 to 12, with `A` | `9`, `09` |
| `A` | `AM` or `PM` | `PM` |
| `mm` | The minutes | `05` |
| `ss` | The seconds | `30` |
| `SSS` | The milliseconds | `250` |
| `Z`, `ZZ` | The offset from UTC, with a colon and without; seconds only when it has them | `+05:30`, `+0530` |

```kavach
use std.time

const day = time.Date(year: 2026, month: 11, day: 4)
print(day.format("D MMM YYYY"))                          // 4 Nov 2026
print(day.format("dddd, MMMM D"))                        // Wednesday, November 4
const at = time.utc(1_793_783_130_000)
print(at.format("ddd, DD MMM YYYY HH:mm:ss 'GMT'"))      // Wed, 04 Nov 2026 09:05:30 GMT
print(at.time.format("h:mm A"))                          // 9:05 AM
const due = try time.parse_date("4 Nov 2026", "D MMM YYYY")
print(due.iso())                                         // 2026-11-04
const mail = "ddd, D MMM YYYY HH:mm:ss ZZ"
const tokyo = try time.zone("Asia/Tokyo")
print(tokyo.format(1_793_783_130_000, mail))             // Wed, 4 Nov 2026 18:05:30 +0900
print(try time.parse_moment("Wed, 4 Nov 2026 18:05:30 +0900", mail))  // 1793783130000
```

The third line there is an HTTP date (RFC 9110): a moment in UTC, through `time.utc`. The last two are a mail date (RFC 2822): a moment with its offset, written by `z.format` and read back, the offset and all, by `parse_moment` in one step. A pattern with no offset is read back as a moment with `z.moment`, since only the zone says which moment the clocks showed.

The rules that keep the usual pattern mistakes out:

- **Names are English, always.** A pattern never depends on the machine's language or region, as C's `strftime` and Java's `MMM` do, so a program writes the same text on every machine, and reads it back.
- **Only the letters in the table are fields.** Any other letter outside quotes is a mistake, so `yyyy`, `dd` and `%Y` don't silently write something else. There is no two-digit year (`YY`): a year is never cut to two digits, the year 2000 problem. `YYYY` is the calendar year, never Java's year of the week, which differs around New Year.
- **Minutes and months can't be swapped.** `mm` (minutes) needs an hour in the same pattern, and `M` or `MM` (the month) a day or a year: so `YYYY-mm-DD` and `HH:MM` are mistakes.
- **A 12-hour clock says AM or PM.** `h` and `hh` need `A`, and `A` needs one of them.
- **Each field appears once**, and a `Date` takes only the fields of a date, a `Time` only those of a time: `d.format("HH:mm")` is a mistake.
- **Only a moment has an offset.** `Z` and `ZZ` are fields of `z.format` and `parse_moment` alone: a `DateTime` has no zone, so `dt.format("HH:mm Z")` is a mistake.
- A pattern that breaks these rules is a mistake in the program, not in its data: it breaks the `require` of `format` or `parse_*` (7.4), a panic: with `YYYY-mm-DD` read while running, `d.format(pattern)` stops with `contract failed: require patterns.fits(pattern, "date", false)`. A pattern known while compiling, as one written in quotes, makes that a compile error (`always-fails`, 7.7). Generated tests (11.5) try only patterns that keep the rules.

Reading takes only what `format` writes:

- `YYYY` is exactly 4 digits, `SSS` 3, and `MM`, `DD`, `HH`, `hh`, `mm` and `ss` 2. `M`, `D`, `H` and `h` are 1 or 2 digits, 2 when 2 are there. Names are written as in the table: `Nov`, not `nov` or `NOV`.
- `parse_date`'s pattern needs the year, the month and the day; `parse_time`'s the hour and the minutes; `parse_datetime`'s all five; `parse_moment`'s all five and an offset. Seconds and milliseconds a pattern leaves out are 0.
- An offset of zero is written `+00:00` or `+0000`, never `Z`, so the text of one pattern always has the same shape. `Z` reads `+05:30` and `ZZ` reads `+0530`, each with seconds when two more digits are there (`+05:21:10`, `+052110`), as `M` takes a second digit. `-0000`, which RFC 2822 writes when the writer's zone is unknown, is read as zero too: its time is UTC.
- A weekday must be the date's: `Tue, 04 Nov 2026` fails, since that day is a Wednesday.
- An impossible date or time fails, as in ISO 8601 text: `31 Feb 2026`, `25:00`.

## The clock in tests

A `test` block (11.8) reads the real clock, as a program does. To check code at a chosen moment, it freezes the clock, as Python's `freezegun`, Ruby's `Timecop` and Jest's fake timers do:

| Function | Does |
|---|---|
| `time.freeze(ms)` | From now on in this test, the clock is fake: `now_ms` gives `ms` (milliseconds since 1970-01-01 UTC), and `sleep`, a round of `every` and the wait of `after` move it on at once instead of waiting. The machine's zone is `UTC` |
| `time.freeze(ms, zone: z)` | The same, with the machine in the `Zone` `z`: what `time.local_zone()` and `time.today()` use |

```kavach
use std.time

test "a trial ends after 30 days" {
    time.freeze(1_767_225_600_000)        // 2026-01-01 00:00 UTC
    const trial = start_trial()
    time.sleep(30.days)
    assert trial.ended()
}
```

```kavach
test "the day changes at midnight in Tokyo" {
    const tokyo = time.Zone(name: "Asia/Tokyo")
    time.freeze(1_767_200_400_000, zone: tokyo)     // 2025-12-31 17:00 UTC, 02:00 in Tokyo
    assert time.today().iso() == "2026-01-01"
    assert time.now().date.iso() == "2025-12-31"
}
```

Calling `time.freeze` again sets the zone again too (`UTC` when it gives none), and makes the clock jump, forward or back, as when a person changes the machine's clock. `monotonic_ms` doesn't jump: on a frozen clock it starts at 0 and counts only what the test slept, as a real one counts only time that passed (decision 0062). `monotonic_ns` is then `monotonic_ms` times 1,000,000, and `sleep_ns` moves the clock on by whole milliseconds, rounded up.

`time.freeze` is only for tests: anywhere but directly in a `test` block it is a compile error. Generated tests (11.5) need no call: their clock is already frozen, at 2026-01-01 00:00 UTC.

## Periods

A **`Period`** is a length of calendar time: whole months, whole days and a `Duration`, as PostgreSQL's `interval` and ISO 8601's durations (`P1Y2M3DT4H5.5S`) hold one. A month is 28 to 31 days long, and a day 23 to 25 hours where the clocks change, so the three are kept apart, and adding a period follows the calendar.

| Field | Is |
|---|---|
| `months` | Whole months, a year being 12; `0` when left out |
| `days` | Whole days; `0` when left out |
| `duration` | The rest, a `Duration`; `0.ms` when left out |

Each may be negative. Invariants (7.3) keep `months` within ±12,000,000 (a million years), `days` within ±365,000,000, and the duration within ±10^15 ms, as durations are kept.

| Function, method or operator | Gives |
|---|---|
| `time.Period(months: 1, days: 2, duration: 3.hours)` | A period; any field may be left out |
| `time.parse_period(text)` | The period of `P1Y2M3DT4H5.5S`; fails with `Invalid(text)` for anything else |
| `p.iso()` | `P1Y2M3DT4H5.5S`, as below |
| `d + p` | For a `Date` `d`: `p`'s months, then its days, as `add_months` and `add_days` move them. A `Date` has no time of day, so a period with a duration other than 0 breaks the `require` of `+` (7.4): add it to a `DateTime` |
| `dt + p` | For a `DateTime` `dt`: the months, then the days, then the duration, on the wall clock |
| `z.add(ms, p)` | The moment `p` after the moment `ms` in the zone `z`: the months and days on the zone's calendar, the time of day kept, and a skipped or repeated time resolved as `z.moment` resolves it; then the duration, as time that passes. A period of only a duration is `ms + p.duration.ms` |

```kavach
use std.time

const p = try time.parse_period("P1Y2M3DT4H5.5S")
print(p.months)                          // 14
print(p.duration.ms)                     // 14405500
print(p.iso())                           // P1Y2M3DT4H5.5S
const due = time.Date(year: 2024, month: 1, day: 31)
print((due + time.Period(months: 1, days: 1)).iso())     // 2024-03-01
const late = try time.parse_datetime("2026-01-31T22:00")
print((late + time.Period(months: 1, duration: 3.hours)).iso())   // 2026-03-01T01:00:00
const berlin = try time.zone("Europe/Berlin")
const noon = berlin.moment(try time.parse_datetime("2026-03-28T12:00"))
print(berlin.iso(berlin.add(noon, time.Period(days: 1))))             // 2026-03-29T12:00:00+02:00
print(berlin.iso(berlin.add(noon, time.Period(duration: 24.hours))))  // 2026-03-29T13:00:00+02:00
```

The clocks in Berlin jump an hour forward on the night of 29 March 2026: one day after noon is noon again, 23 hours later, while 24 hours later is 13:00.

The rules of adding, as PostgreSQL and JavaScript's `Temporal` add:

- **Months first, then days, then the duration.** A month too short for the day gives its last day, as `add_months` does, so January 31 and `P1M1D` is March 1 in 2024: February 29, and a day.
- A negative period goes back in the same order.
- Two periods are equal when their months, days and durations are: `P1Y` is `P12M`, but `P1D` is not `PT24H`, since a day is not always 24 hours.

**As text**, a period is written as ISO 8601 writes a duration:

- `P`, then the years, months and days, then `T` and the hours, minutes and seconds, each only when it is not 0: `P1Y2M3DT4H5.5S`. A period of nothing is `PT0S`.
- Years are the whole twelves of the months, and the hours and minutes are taken from the duration; days are never turned into weeks or months, nor hours into days.
- Seconds have the milliseconds as a fraction, without zeros at its end: `5.5S`, `0.25S`.
- A negative part has its own sign, as PostgreSQL and Java write it: `P-1Y-2M`, `PT-0.5S`.

`time.parse_period` reads that, and also:

- weeks, `W`, of 7 days each, between the months and the days: `P2W` is `P14D`;
- a `-` before the `P`, which turns the whole period around, as `Temporal` writes it: `-P1M1D` is `P-1M-1D`.

The units come in the order above, each at most once, and there is at least one. A number has 1 to 12 digits. Only seconds have a fraction: a `.` and 1 to 9 digits, of which digits past milliseconds are dropped, as for times of day. `P`, `PT`, `P1D2M`, `P1.5D`, lower-case letters, a comma before a fraction, spaces, and a period past the invariants' limits fail with `Invalid(text)`.

In JSON, a `Period` is this text too: decoding reads it as `time.parse_period` does, and other text is a problem expecting ``a period such as `P1Y2M3DT4H5.5S` `` (spec [2.12](../02-types/12-json.md)). Its schema is `{"type": "string", "format": "duration"}`.

Chosen 2026-12-08, for a maintainer's review: a `Date` plus a period with a duration is a broken `require`, rather than a date that drops the hours or a `DateTime`; text with commas, a fraction of hours or minutes, or several `T`s is refused.

## Open questions

- `time.local_zone()` needs no capability, as `time.zone` doesn't, though the zone says roughly where a person is: a maintainer accepted this with [decision 0196](../../decisions/0196-reading-the-machines-zone.md) (2026-12-08), which amends [decision 0064](../../decisions/0064-time-zones-through-jiff.md)'s "Kavach never reads the machine's own zone".
- A maintainer accepted these as built (`time.local_zone()`, 2026-12-08): it is `UTC` on a fake or frozen clock rather than under a `System` fake; a `TZ` set to a name the database lacks is passed over, not an error; and on Windows a `TZ` that `jiff` can't read gives `UTC` rather than the system's zone.
- `time.local_zone()`, and `time.today()` through it, in a recorded run (10.18) and in a durable handler run again after a crash (8.5) read the machine's zone again, not the one they read before, so a replay on a machine in another zone can give another date. A handler that keeps a date uses a named zone.
