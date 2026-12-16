# 0306. Unknown fields are the developer's choice, and a field's own name is caught by default

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** [0290](0290-json-names-of-fields.md), [0296](0296-unknown-fields-are-skipped.md), spec [2.12](../spec/02-types/12-json.md#unknown-fields)

## Context

A field may have another name in JSON (0290), and a reader of JSON skips the fields its type doesn't have (0296). Together they lose data without a word: with `user_id: Int?` named `userId` in JSON, data that says `user_id` is skipped, and the field is `none`. It happens when data was written before the type got its JSON names, or by a program that uses the other style.

No fixed rule fits every program. One reads a service that may hold anything, one checks a request strictly, one reads old and new files alike.

## Decision

1. **What happens to an unknown field is the developer's choice,** and Kavach only picks the default. `JsonUnknown` has three variants: `Refuse` and `Ignore` as before, and `CheckNames`, the new default.
2. **`CheckNames` skips unknown fields, but not a field's own name** where the data has that name, no field has it as a JSON name, and the field's JSON names are all missing. That is a problem at the record. It names the JSON name, and the two ways to allow it: a second name, or `JsonUnknown.Ignore`.
3. **`Ignore`, written out, skips everything,** this case too. `Refuse` refuses every unknown field.
4. **A field may have several names in JSON:** `user_id: Int? as "userId" | "user_id"`. Reading takes any of them, writing uses the first. Data with two at once is a problem, whatever the choice.
5. **An inline union** doesn't pass over a member that fits but for such a name: that is the problem, rather than another member taken in silence.
6. **The program's own state** (journals, `spawn process`) is kept by the fields' own names (0290, point 4), so nothing is checked there and old journals are read as before.

A third variant is needed, not only a default with no name: `json.decode_fields` and every function that passes the choice on need a value to write as their own default.

## Consequences

- Data lost by a renamed field is an error the first time it is read, with the line to write.
- Data that rightly holds another meaning under a field's own name is refused until the program writes `Ignore`. The check is by the exact own name only, so this is rare.
- A `match` on a `JsonUnknown` has one more variant to cover.
- A program can move its data from one name to another: read both, write the new one, and drop the old name later.
- `json.schema` lists a field once, by its first name, and all its names in `"x-names"` when it has several. `std.table` reads them there, so a CSV's header may use any. `ask<T>` leaves the note out, as structured outputs take only the keywords they know.
- Reading stays fast. Decoding 5,000 orders with their items takes 0.8% more instructions than before with or without JSON names, and 2.1% more when about a third of the fields are skipped (native code, counted by callgrind on 2026-12-16). In time, the difference is below what the same program varies by from run to run.

## Alternatives considered

- **Reading a field's own name always.** Two names could then fill one field in any type, though nobody wrote that. Ruled out in 0290.
- **The check in `Ignore`, with no new variant.** A program that wants to skip everything would have no way to say it.
- **Other names for the default:** `Check` doesn't say what is checked, `Default` says nothing, and `IgnoreOthers` reads like `Ignore`.
- **Any near name is a problem** (`userID` for `userId`): services do send several spellings with different meanings, and a required field's problem already shows the near one.
- **The first of two names wins.** One value would then be lost without a word, which is what this record is about.
- **`also "user_id"`, or a list, for the other names.** `|` already means "or" in a type and a pattern.
