# 2.4 Records

```kavach
type User {
    name: String
    email: String
    age: Int = 0          // default value
}

const anna = User(name: "Anna", email: "anna@example.com", age: 31)
```

- Records are created with **named arguments**. Fields with defaults may be left out.
- **A field that may be left out:** `nickname?: String` is short for `nickname: String? = none`. Its type is `String?` (2.7), and a record made without it holds `none`. A field written `nickname: String?` must still be given, perhaps as `none`. Writing both (`nickname?: String?`) is an error.

```kavach
type Triage {
    urgent: Bool
    summary?: String       // String?, none when left out
}

const t = Triage(urgent: true)
print(t.summary ?? "no summary")       // no summary
```
- **A field's name in JSON** may be another: `kind: String as "type"`, or several, `as "userId" | "user_id"`, or `json camel` for the whole record (2.12, [*JSON names*](12-json.md#json-names)).
- Records are **values**: assigning or passing a record never shares it (see chapter 6).
- A record may have no fields, as a marker: `type Ready {}`, made with `Ready()`.

### Updating a record

`with` creates a copy with some fields changed:

```kavach
const older = anna with { age: anna.age + 1 }
```

`with` also takes a `partial` value (2.24): `user with changes` copies `user` with each field `changes` gives a value or clears; a field left out of `changes` keeps its value.

Through a `let` binding, fields can be assigned directly. This changes only that variable's value:

```kavach
let user = anna
user.age = 32       // `anna` is unchanged
```
