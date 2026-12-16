# bigint.text

`b.text(places: n, thousands: mark)` gives a `BigInt` as text for people, with every digit it has ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-huge-count](basic-a-huge-count.kav) | basic | positive | text parts the digits of a BigInt, however many it has. |
| n/a | forms | | the same for every number type: [int/text](../../int/text/README.md) has it |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | the same for every number type: [int/text](../../int/text/README.md) has it |
| n/a | types | | a `BigInt` is one type |
| n/a | nest | | the same for every number type: [int/text](../../int/text/README.md) has it |
| n/a | chain | | the same for every number type: [int/text](../../int/text/README.md) has it |
| n/a | places | | the same for every number type: [int/text](../../int/text/README.md) has it |
| n/a | mix | | the same for every number type: [int/text](../../int/text/README.md) has it |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | zero, past both ends of `Int`, with places, with no arguments |
| [misuse-a-char-for-the-mark](misuse-a-char-for-the-mark.kav) | misuse | negative | The thousands mark is text, so a Char held in a constant doesn't fit it: String(mark) makes it text. |
| n/a | fails | | the same for every number type: [int/text](../../int/text/README.md) has it |
| [recipes-factorials-with-marks](recipes-factorials-with-marks.kav) | recipes | positive | Factorials past what an Int holds are worked out in a loop and shown with thousands marks. |
| n/a | stages | | the same for every number type: [int/text](../../int/text/README.md) has it |
