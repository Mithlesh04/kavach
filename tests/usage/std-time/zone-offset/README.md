# std.time.zone_offset

`time.zone_offset(name, ms) -> Int?` gives how far the named zone of the IANA database is ahead of UTC at the moment `ms`, in seconds (negative west of Greenwich), and `none` for any other name, a fixed offset such as `+05:30` included. It is what the zone methods are built on, and needs no capability. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-half-hour-zone](basic-a-half-hour-zone.kav) | basic | positive | Asia/Kolkata at the moment 0 |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | `name:` and `ms:` by name |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | variables, a joined name, a literal moment |
| n/a | types | | it takes a `String` and an `Int` and gives an `Int?`; it has no type parameter |
| [nest-in-hours](nest-in-hours.kav) | nest | positive | inside a division, in hours |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | `?.abs()` on a zone west of Greenwich |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside a lambda `map` runs |
| [mix-if-let-on-the-name](mix-if-let-on-the-name.kav) | mix | positive | `if let` in a `for` loop, a fixed offset among the names |
| [mix-match-the-optional-with-guards.cases.toml](mix-match-the-optional-with-guards.cases.toml) | mix | positive, 4 rows | its `Int?` matched with a `none` arm and guards, in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | summer and winter time, UTC+14, UTC, a fixed offset, an empty and an unknown name |
| [misuse-optional-as-int](misuse-optional-as-int.kav) | misuse | negative | an `Int?` kept as an `Int` |
| n/a | fails | | it never fails: a name it doesn't know gives `none` (14.4) |
| [recipes-a-team-across-zones](recipes-a-team-across-zones.kav) | recipes | positive | each teammate's offset in minutes |
| [recipes-offsets-as-clock-text](recipes-offsets-as-clock-text.kav) | recipes | positive | offsets written as `+05:30` |
| [recipes-summer-winter-and-unknown-names](recipes-summer-winter-and-unknown-names.kav) | recipes | positive | summer and winter offsets; `none` for no named zone |
| n/a | stages | | 14.4 checks no zone name while compiling: a name written out and one read while running give the same result |
