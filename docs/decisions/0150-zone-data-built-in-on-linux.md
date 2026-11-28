# 0150. Zone data built in on Linux too, and UTC needs none

- **Status:** Accepted (a maintainer's choice, 2026-11-29)
- **Date:** 2026-11-29
- **Changes:** spec 14.4; amends [decision 0064](0064-time-zones-through-jiff.md), which built a copy of the zone database in on Windows only

## Context

[Decision 0064](0064-time-zones-through-jiff.md) reads the IANA time zone database from the operating system on Linux and macOS, and builds a copy into the program only on Windows.

The Linux tests in a slim Ubuntu container (2026-11-26) found what that means on a machine without `/usr/share/zoneinfo`: `time.zone("Asia/Kolkata")` fails with `UnknownZone`. Even `time.zone("UTC")` fails, although UTC has no rules to look up. Containers and slim servers often leave the `tzdata` package out, so a program that works on a developer's laptop fails where it is deployed.

## Decision

- **Linux builds the copy in too, and uses it only when the system has no database.** The system's database comes first, as before, because it is kept current. When there is none (no `TZDIR` and none of the usual folders), the program uses the copy built into it. Go offers the same with `time/tzdata`. Through `jiff`, this is the `tzdb-bundle-always` feature in place of `tzdb-bundle-platform`.
- **The choice is made once, for the whole database.** If the system has a database, every zone comes from it. A name the system's database lacks is unknown, even if the copy has it.
- **macOS keeps the system's database only.** It always has one, so a copy would only make programs larger. Windows keeps the copy, as before.
- **UTC needs no database.** `UTC` and `Etc/UTC`, in any case of letters as the database's names are, are always zone offset zero, on every system, with or without a database.

```kavach
use std.time

// Works in a container without tzdata.
const utc = try time.zone("UTC")
print(utc.at(0).iso())                       // 1970-01-01T00:00:00
const india = try time.zone("Asia/Kolkata")
print(india.offset_seconds(0))               // 19800
```

## Consequences

- A program that uses zones works the same on every Linux machine, with or without `tzdata`.
- On a Linux machine without a database, a zone's rules are as current as the Kavach that built the program, as on Windows.
- A program that uses zones is about 200 KB larger on Linux (the copy is 202 KB). A program that doesn't use zones doesn't link the copy ([decision 0024](0024-pay-only-for-what-you-use.md)), so its size doesn't change.

## Alternatives considered

- **Keep 0064: the system's database only on Linux.** Programs fail in containers, and the fix (install `tzdata`) is far from the error.
- **Always use the copy, even when the system has a database.** Every machine would agree, but the rules would be only as current as the build, and Linux machines keep theirs current.
- **Fall back to the copy one zone at a time.** A name the system lacks would then come from the copy. Two databases of different ages would then answer within one program, which is harder to reason about. It can be added later if a real case needs it.
- **Copy in only UTC.** It fixes the worst case but still fails on every named zone in a container.
