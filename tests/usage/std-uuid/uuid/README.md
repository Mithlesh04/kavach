# std.uuid.Uuid

`uuid.Uuid(high: Int, low: Int)`: a 128-bit identifier, as RFC 9562 defines it, held as a record of two `Int`s, its first and its last 64 bits, each negative when its first bit is 1. `uuid.Uuid(high: 0, low: 0)` is the nil UUID and `uuid.Uuid(high: -1, low: -1)` the max one. Two are equal when their bits are. In JSON it is its text. Spec [14.36](../../../../docs/spec/14-standard-library/36-uuid.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-nil-uuid](basic-the-nil-uuid.kav) | basic | positive | both halves 0 |
| [forms-made-or-parsed](forms-made-or-parsed.kav) | forms | positive | made from its halves, or parsed |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | its halves are `Int`s, given as any `Int` is |
| [types-a-dict-key](types-a-dict-key.kav) | types | positive | a dict's key |
| [nest-the-two-halves](nest-the-two-halves.kav) | nest | positive | `high` and `low` read |
| n/a | chain | | its methods chain in their folders |
| n/a | places | | a record works wherever a value does |
| [mix-a-list-in-json](mix-a-list-in-json.kav) | mix | positive | a list of them in JSON |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | nil, max, the top bit, `Int`'s largest |
| [misuse-a-half-left-out](misuse-a-half-left-out.kav) | misuse | negative | `low` left out |
| n/a | fails | | every two `Int`s make a `Uuid` |
| [recipes-an-allow-list-from-json](recipes-an-allow-list-from-json.kav) | recipes | positive | user ids read from JSON |
| [recipes-nil-id-for-no-parent](recipes-nil-id-for-no-parent.kav) | recipes | positive | the nil UUID as the parent of a top comment |
| [recipes-ids-kept-as-two-columns](recipes-ids-kept-as-two-columns.kav) | recipes | positive | an id built from two database columns |
| n/a | stages | | a record of two `Int`s: no stage changes it |

A record in JSON, decoding upper case, bad text and the schema: conformance [uuids-are-text-in-json](../../../conformance/14-standard-library/uuids-are-text-in-json.kav).
