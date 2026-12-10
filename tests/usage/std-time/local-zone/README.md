# std.time.local_zone

`time.local_zone() -> Zone` gives the zone the machine is set to: the one `TZ` names, when it names one; then, on Linux and macOS, the zone `/etc/localtime` links to and the name in `/etc/timezone`; on Windows, the system's setting. A name the database lacks is passed over; with none left it is `UTC`, so it never fails. It needs no capability. On a fake or frozen clock under `kavach test`, it is `UTC`. See [spec 14.4](../../../../docs/spec/14-standard-library/04-time.md#the-machines-zone).

Every case that prints a zone sets `TZ` with `Env:`, so the result is the same on every machine. The edges table passes `TZ` over and reads the machine's own zone, so it prints only what holds on any machine (`Needs: machine`).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-zone-tz-names](basic-the-zone-tz-names.kav) | basic | positive | `TZ=Asia/Kolkata` |
| n/a | forms | | one way to call it; the ways `TZ` names a zone are the inputs |
| n/a | layout | | made by the tool from the other cases |
| [inputs-ways-tz-names-a-zone.cases.toml](inputs-ways-tz-names-a-zone.cases.toml) | inputs | positive, 3 rows | a name, a name after `:`, `UTC` |
| n/a | types | | it takes nothing and gives a `Zone` |
| [nest-offset-of-the-zone](nest-offset-of-the-zone.kav) | nest | positive | `offset_seconds` of the zone in one expression |
| [chain-a-moment-on-local-clocks](chain-a-moment-on-local-clocks.kav) | chain | positive | `iso` of a moment |
| [places-a-function-with-no-uses](places-a-function-with-no-uses.kav) | places | positive | a `pub fn` with no `uses` |
| [mix-moments-on-the-machine-s-clock-in-a-lambda.cases.toml](mix-moments-on-the-machine-s-clock-in-a-lambda.cases.toml) | mix | positive, 4 rows | kept by a lambda, a `for` loop over `enumerate`, an `if` expression, with `TZ` set |
| [edges-tz-that-names-no-zone.cases.toml](edges-tz-that-names-no-zone.cases.toml) | edges | positive, 2 rows | a name the database lacks and a POSIX rule are passed over |
| [conformance: time-local-zone-is-a-known-zone](../../../conformance/14-standard-library/time-local-zone-is-a-known-zone.kav) | edges | conformance | a zone the database has, with no `uses` |
| n/a | fails | | it never fails: `UTC` stands in |
| [misuse-try-where-nothing-fails](misuse-try-where-nothing-fails.kav) | misuse | warning | `try` on a call that can't fail |
| [misuse-a-zone-name-given](misuse-a-zone-name-given.kav) | misuse | negative | a name given, as to `time.zone` |
| [recipes-a-meeting-on-the-person-s-clock](recipes-a-meeting-on-the-person-s-clock.kav) | recipes | positive | a meeting shown on New York's clocks |
| [recipes-a-greeting-by-the-local-hour](recipes-a-greeting-by-the-local-hour.kav) | recipes | positive | a greeting by the local hour, `TZ=Asia/Kolkata` |
| [recipes-file-names-in-local-time](recipes-file-names-in-local-time.kav) | recipes | positive | file names in local time, `TZ=Europe/Berlin` |
| [stages-utc-under-a-frozen-clock](stages-utc-under-a-frozen-clock.kav) | stages | positive | `TZ`'s zone when run, `UTC` in a test on a frozen clock |
| [conformance: time-local-zone-is-utc-on-a-test-clock](../../../conformance/14-standard-library/time-local-zone-is-utc-on-a-test-clock.kav) | stages | conformance | `UTC` on a frozen and on a fake clock |
