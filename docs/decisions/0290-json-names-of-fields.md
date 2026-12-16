# 0290. JSON names of fields: `as "type"` and `json camel`

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-16
- **2026-12-16:** a field may have several names, `as "userId" | "user_id"`, when the type writes them, and its own name in the data in place of its JSON name is a problem by default ([0306](0306-unknown-fields-are-the-developers-choice.md)). This changes point 3 and the fourth consequence.
- **Changes:** a section in [2.12](../spec/02-types/12-json.md#json-names); a row in [1.6](../spec/01-basics/06-keywords.md)

## Context

JSON from the web names its fields as JavaScript does (`userId`), by words that are Kavach keywords (`type`), or by text that is no name at all (`content-type`). Kavach's fields are `snake_case` (1.5) and can't be keywords (1.6). So `json.decode<User>` failed with "no field of this name", and common API data could not be read into a record.

What other languages do:

| | One field | Every field | Automatic |
|---|---|---|---|
| Rust, serde | `#[serde(rename = "type")]` | `#[serde(rename_all = "camelCase")]` on the type | No |
| Swift | `case kind = "type"` in a `CodingKeys` enum that lists every field | None on the type; `convertFromSnakeCase` is set on the decoder | No |
| Go | `` Kind string `json:"type"` `` | None: a tag per field | Matches whatever the case, a known source of bugs |
| Kotlin | `@SerialName("type")` | A naming strategy on the `Json` object | No |
| TypeScript, Zod | Not needed, any name is a key; to rename, `.transform(…)` by hand | By hand | No |

Serde's pair covers almost every program: one name beside the field, and one rule on the type. Swift's list repeats every field to rename one. A setting on the decoder (Swift, Kotlin) is out of sight of the type, so the same type means different JSON in different calls.

## Decision

```kavach
type Event json camel {
    user_id: Int
    kind: String as "type" = "unknown"
}
```

1. **`as "type"` after a field's type** gives it that name in JSON. `as` already means "under another name" (`use std.json as js`), it is a keyword, and nothing else takes it in a type or an expression, so it parses with no ambiguity. It goes before the default, next to what it names: a default may be a long expression. A record field and a variant's field take it.
2. **`json camel` before a record's `{`** names each field in camelCase, both ways. Both are contextual words (1.6): after a type's name, parameters and interfaces only `=` or `{` could come, so `json` and `camel` stay ordinary names everywhere else. A field's own `as` wins. The exact rule is a table in the spec.
3. **The JSON name is the field's only name in JSON.** Accepting both would let data hold one field twice.
4. **What the program keeps for itself uses the field's own name:** journals and `spawn process`. Giving a type JSON names must not break a run that waits to go on.

Also decided:

- **Made types** (`User only user_id`) keep the names, so such a type differs from `(user_id: Int)` written out, where 2.24 said the shape is the type. Without this, one value would be written under different names depending on the type it last passed through. A literal fits either.
- **`json.decode_fields` takes JSON names,** like all of `std.json`. A database whose columns are `user_id` needs a record without `json camel`, or a query that names its columns (`select user_id as "userId"`). Taking the field's own names there would fit databases better, but `json.schema`, which query checks read, gives the JSON names.
- **A CSV's columns** (`std.table`) are headed by the JSON names, as they come from the schema.
- **`json camel` is not for unions.** Their variants' fields take `as`.

## Consequences

- API data is read into records with Kavach's own field names.
- A field named with `as` can have any JSON name, so a keyword or a name with `-` is no longer a reason to use `Json`.
- Renaming a field in code can keep the data as it is, with `as`.
- Giving a field another JSON name makes its old name an unknown field, which decoding skips ([0296](0296-unknown-fields-are-skipped.md)). A required field is then a problem that shows the near name; an optional one is `none` and one with a default takes it, with no message. `unknown: JsonUnknown.Refuse` finds such data.
- A schema, a model's answer, a web client and a binding all see the same name.

## Alternatives considered

- **Matching names whatever their case or `_`, as Go does.** Nothing to write, but two keys can then fill one field, which has let data past checks. Ruled out: nothing automatic.
- **The name beside the field's name,** `kind as "type": String`. It reads well, but pushes the type away from the field, and the types of a record no longer line up.
- **After the default,** `kind: String = "unknown" as "type"`. It looks like it names the default. Writing it is an error that shows the right order.
- **Attributes,** `@json("type")`. Kavach has none; a word that exists is enough.
- **A setting on the call,** `json.decode<User>(text, names: JsonNames.Camel)`. Every call, and every library that decodes for the program (`http.get_json`, `ask<T>`), would need it, and forgetting it once gives different JSON.
- **More rules** (`json kebab`, `json pascal`, `json upper`). `json` before the word leaves room for them; no program has needed one yet.
