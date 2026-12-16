# 0296. Decoding skips fields the type doesn't have

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-16
- **2026-12-16:** the default is now `JsonUnknown.CheckNames`, which skips unknown fields but catches a field's own name in place of its JSON name; `Ignore` is as here when written out ([0306](0306-unknown-fields-are-the-developers-choice.md)). This changes points 1 to 3.
- **Changes:** [0096](0096-unknown-fields-are-refused.md), spec [2.12](../spec/02-types/12-json.md#212-json) and [2.6](../spec/02-types/06-unions.md)

## Context

`json.decode` refused a field the type doesn't have, and `http.get_json` skipped it (decision 0096). So the same JSON worked or failed by the function that read it. Most JSON a program reads comes from another program, which may add a field at any time, and a type usually names only the fields it needs.

## Decision

1. Every reader of JSON into a type skips fields the type doesn't have: `json.decode`, `decode_value`, `decode_fields` and `items`, `http.read_json`, the client's `get_json` and its kin, `ask<T>`, and what a plugin and its game send each other.
2. `unknown: JsonUnknown.Refuse` refuses them, at their paths, as before. `JsonUnknown.Ignore` is the default.
3. An inline union (2.6) is read as its first member that has every field; when there is none, as the first it fits with the others skipped. Without this, `Id | User` would lose a user's name.
4. Files Kavach reads for itself, such as `kavach.toml`, still refuse a key they don't know.
5. The help line for a program that ended with such an error is gone: only a program that wrote `JsonUnknown.Refuse` sees the error.

## Consequences

- A misspelled optional field in a request, `quantiy`, is taken as missing unless the server asks for `Refuse`. A required one is still a problem: its field is missing.
- `json.schema<T>()`, and the schema `ask<T>` sends a provider, still say `additionalProperties: false`: a schema tells a sender what to write, and structured outputs take only closed objects. Reading is wider than the schema on purpose, for a sender that is newer than the program.
- `json.decode_texts` and CSV are read by the names the program gives, not from JSON, so a name with no field is still a problem there.

## Alternatives considered

- **Refuse everywhere,** the client too: typed clients would break whenever a service adds a field.
- **A warning printed for each skipped field:** noise for every service with more fields than the program needs.
