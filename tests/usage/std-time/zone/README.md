# std.time.zone

`time.zone(name) -> Zone`, which can fail: a named zone of the IANA database, or a fixed offset such as `+05:30`; fails with `UnknownZone(name)` for a name the database lacks or an offset that can't be. Its methods: `at`, `format`, `moment`, `resolve`, `offset_seconds`, `iso`. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#time-zones).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-named-zone](basic-a-named-zone.kav) | basic | positive | `Asia/Kolkata`'s `iso` |
| n/a | forms | | named zones and fixed offsets are both names, shown in `inputs`; handling its error is shown in [parse-date](../parse-date/README.md) |
| n/a | layout | | made by the tool from other cases |
| [inputs-names-from-a-list](inputs-names-from-a-list.kav) | inputs | positive | names and offsets from a list |
| n/a | types | | it takes a `String` and gives a `Zone` |
| [nest-offset-in-winter](nest-offset-in-winter.kav) | nest | positive | `offset_seconds` of a zone made in place |
| [chain-wall-clock-then-format](chain-wall-clock-then-format.kav) | chain | positive | `at`, then `format` |
| [places-a-function-that-passes-the-error-on](places-a-function-that-passes-the-error-on.kav) | places | positive | in a helper that passes its error on |
| [mix-a-wall-clock-to-another-city](mix-a-wall-clock-to-another-city.kav) | mix | positive | with `moment` and a `DateTime` |
| [mix-offices-with-a-fallback-zone.cases.toml](mix-offices-with-a-fallback-zone.cases.toml) | mix | positive, 5 rows | a record's zone name, `catch` falls back to UTC, a guard on the offset |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | zero offsets write `Z`, a negative offset |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | names the database lacks, an impossible offset |
| [recipes-a-moment-in-four-cities](recipes-a-moment-in-four-cities.kav) | recipes | positive | a world clock |
| [recipes-who-can-join-the-call](recipes-who-can-join-the-call.kav) | recipes | positive | one moment on four clocks, against working hours |
| [recipes-an-unknown-zone-falls-back-to-utc](recipes-an-unknown-zone-falls-back-to-utc.kav) | recipes | positive | an unknown name reported, UTC used; a fixed offset |
| n/a | stages | | no stage changes the result: a zone's name is looked up while running, written in the code or not |

Skipped and repeated times: conformance [zones-move-a-skipped-time-later](../../../conformance/14-standard-library/zones-move-a-skipped-time-later.kav), [zones-take-a-repeated-time-earlier](../../../conformance/14-standard-library/zones-take-a-repeated-time-earlier.kav).
