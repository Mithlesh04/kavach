# 2.12 Json

`Json` holds data whose shape is only known when the program runs: a JSON document from a file or a web service, or a value you build to send. It is a built-in union, so `match` sees every case:

```kavach
type Json = Null |
    Boolean(value: Bool) |
    Number(digits: String) |
    Text(value: String) |
    Array(items: [Json]) |
    Object(fields: {String: Json})
```

A `Number` keeps the digits it was written with, exactly (`"12345678901234567890"`, `"0.1"`, `"-2.5e10"`), so no number is changed by reading it and writing it out again ([decision 0071](../../decisions/0071-json-numbers-keep-their-digits.md)). The methods below read it as the number type a program needs. Objects keep their keys in order, like dicts (2.2).

### Reading

Reading never panics. `j["key"]` and `j[i]` give the field or item, or `Null` when there is none (not an object or list, a missing key, an index out of range), so reads chain. A method then gives the value as an optional:

```kavach
use std.json

const doc = try json.parse(body)
const name = doc["user"]["name"].text() ?? "guest"
const first_tag = doc["tags"][0].text()            // String?
for item in doc["items"].list() ?? [] {
    print(item["price"].float() ?? 0.0)
}
```

| Method | Gives |
|---|---|
| `text()` | `String?`: the text of a `Text` |
| `int()` | `Int?`: a `Number` written without a fraction or exponent that fits `Int` |
| `bigint()` | `BigInt?`: a `Number` written without a fraction or exponent, of any size, or a `Text` holding one (as `big_as_text` writes it) |
| `float()` | `Float?`: a `Number`, as the nearest `Float`; `none` past `Float`'s range |
| `decimal()` | `Decimal?`: a `Number`, exactly, or a `Text` holding one |
| `bool()` | `Bool?`: the value of a `Boolean` |
| `list()` | `[Json]?`: the items of an `Array` |
| `object()` | `{String: Json}?`: the fields of an `Object` |
| `is_null()` | `Bool`: whether it is `Null` |
| `len()` | `Int`: the items of an `Array` or fields of an `Object`, otherwise 0 |

### Building

Where a `Json` is expected, literals become `Json` values: numbers, text, `true`, `false`, `none` (which becomes `Null`), lists and dicts with text keys, at any depth. Inside such a literal, any other expression is converted too, as `json.of` converts it (below):

```kavach
const order: Json = {
    "id": 1042,
    "customer": user.name,
    "items": ["pen", "ink"],
    "paid": true,
    "note": none,
}
```

`json.of(value)` converts any value (below). A `Json` is a value like any other (chapter 6): copies never share changes, and it is freed as soon as nothing holds it. It prints as compact JSON text. Two `Json` values are equal when they are the same variant with equal contents; objects compare like dicts, so the order of keys doesn't count (1.8). Compared with a literal, the literal becomes a `Json`: `value == 2` is true when `value` is the JSON number `2`, and `value == "ok"` when it is the text `ok`.

### std.json

| Function | Gives |
|---|---|
| `json.parse(text) ! JsonError` | The `Json` value written in `text`, which must be standard JSON (RFC 8259) |
| `json.parse(text, comments: true) ! JsonError` | The same, also taking `//` and `/* */` comments and a trailing comma in arrays and objects (JSONC, as configuration files are written) |
| `json.decode<T>(text) ! JsonError` | A `T` read straight from `text`, with no `Json` in between |
| `json.decode_value<T>(j) ! JsonError` | A `T` read from the `Json` value `j` |
| `json.decode_fields<T>(names, values) ! JsonError` | A record `T` read from its fields' names and `Json` values, such as a database row's columns: field `names[i]` from `values[i]` (below) |
| `json.items<T>(source) -> Stream<T> ! JsonError` | The items of the JSON array in `source`, a `Stream<Bytes>`, read one at a time (below) |
| `json.decode<T>(text, unknown: JsonUnknown.Refuse)` | The same, saying what to do with fields `T` doesn't have: one of the [three choices](#unknown-fields) below (`decode_value`, `decode_fields` and `items` take it too) |
| `json.of(value, big_as_text: false)` | `value` as a `Json`; `big_as_text: true` writes each `BigInt` and `Decimal` as text |
| `json.stringify(value, indent: 0, big_as_text: false)` | JSON text for any value; `indent` above 0 puts each field and each item on its own line, indented by that many spaces a level, as JavaScript's `JSON.stringify` lays it out. Text is escaped as little as RFC 8259 allows: `"`, `\` and the control characters |
| `json.schema<T>()` | The [JSON Schema](https://json-schema.org) of `T` as a `Json`: what `ask<T>` sends a model (8.4), for modules that work from a type's shape (14.14). A `secret` field (2.11) is marked `"writeOnly": true`, so a library sees that it can't be written out |
| `json.describe(f) -> FnSchema` | The function `f` described: its name, doc comment, parameters with their schemas, the schemas of its result and error, the capabilities it `uses`, and its `example` clauses as text |
| `json.decode_texts<T>(names, texts) ! JsonError` | A record `T` read from the texts of its fields, such as a CSV row's cells: field `names[i]` from `texts[i]` (below) |
| `json.encode_texts(value) -> [String?]` | The fields of the record `value`, in the order written, each as `print` writes it: the reverse of `decode_texts` (below) |

**Encoding** works on every value ([decision 0132](../../decisions/0132-json-for-every-value.md)):

- Numbers (sized integers too), `Bool`, `String`, and `Char` (text of one character). `Decimal` and `BigInt` are numbers with all their digits; `big_as_text: true` writes them as text instead, for readers such as JavaScript that round numbers past 2^53. `NaN` and infinities are written as `null`, and a negative zero `Float` as `0.0`, as JavaScript does; JSON text read in and written back keeps its own `-0.0`.
- A `Float` or `Float32` keeps its point, as `print` shows it (1.11): `2.0` is written `2.0`, not `2`, so it reads back as a `Float`.
- Lists, sets and tuples are arrays. Records are objects, with the fields in declared order; an anonymous record's, in the order its type writes them (2.14). Dicts are objects, with their keys as text (below), in the dict's order; decoding one keeps the document's.
- An optional is its value, or `null` for `none`. A union variant without fields is its name as text; one with fields is `{"Variant": {fields}}`. A variant that carries a value (2.6) is that value instead: its text, or its number (below).
- `Bytes` is base64 text, and `std.time`'s `Date`, `Time`, `DateTime` and `Period` are ISO 8601 text, and `std.uuid`'s `Uuid` its text (all below). `std.net`'s `IpAddress` and `Cidr` are their text, such as `"10.0.0.0/8"` ([14.10](../14-standard-library/10-net.md#ip-addresses-and-networks)). `Json` is itself.
- `Shared(x)` is `x`. A `Weak` is its value while it lives, and `null` once it was freed.
- A `secret` field (2.11) is written `"<secret>"`, as `print` shows it (1.11), so a secret never reaches JSON. Reading that text back into a `secret` field is a problem in every reader, whatever the field's type: the value was never saved (a maintainer, 2026-12-16). To save one, write it with `reveal(…)` into a type made for saving, whose field isn't `secret`, or keep it in an environment variable (10.13) or the system's secret store ([14.30](../14-standard-library/30-app.md)).
- Values with no JSON meaning, such as functions, ranges (2.2), `Task`, `Channel`, files and sockets, are written as their printed form, `"<function>"`. This goes one way: `json.decode` of a type that holds one is a compile error.

**Keys.** A JSON key is text, so each dict key is written as text: a `String` as itself; numbers, `Bool`, `Char` and `BigInt` as their text; a union variant without fields as its name, or as its value when it carries one; and any other key (a list, tuple, record, dict or set) as its own compact JSON, as text. Decoding reads each key back as the dict's key type says, and a key that doesn't read as one is a `Mismatch` at its path.

```kavach
print(json.of({1: "x", 2: "y"}))          // {"1":"x","2":"y"}
print(json.of({[[2, 3, 4]]: "name"}))     // {"[2,3,4]":"name"}
print(json.of({true: 1, false: 0}))       // {"true":1,"false":0}
const back = try json.decode<{Int: String}>(`\{"1": "x"}`)
print(back[1])                            // x
```

**Variants that carry values** (2.6) are written and read as their values, so a type can hold what another system sends. Writing gives the text, or the number; reading takes only a value, not a name, and anything else is a `Mismatch` expecting "a variant of `PaymentStatus`". A variant still prints as its name.

```kavach
use std.json

type PaymentStatus = Succeeded = "succeeded" | Processing = "processing" | RequiresAction = "requires_action"

type Payment {
    id: String
    status: PaymentStatus
}

const p = try json.decode<Payment>(`\{"id": "pi_1", "status": "requires_action"}`)
print(p.status)                // RequiresAction
print(json.stringify(p))       // {"id":"pi_1","status":"requires_action"}
print(json.of(Code.NotFound))  // 404, for `type Code = Ok = 200 | NotFound = 404`
```

**Decoding** is the reverse, and strict about values: an integer field takes only a number written without a fraction or exponent that fits its type, and a `BigInt` field one of any size, or one written as text; a `Float` field takes any number, as the nearest `Float`; a `Decimal` field takes any number exactly, or one written as text, and a `Decimal<digits: d, places: p>` field only one it holds with no rounding (2.1); text, booleans, arrays and objects must match. A number that doesn't fit its field is a `Mismatch`, as any other value that doesn't fit is. A missing field takes its default or `none` if it has one, otherwise decoding fails. A field set to `null` is not missing: it is `none` for an optional field, and a `Mismatch` for any other, even one with a default (only `ask<T>` reads it as missing, 8.4). A field the type doesn't have is skipped, wherever it is, and its value never reaches the program: another program's JSON may gain fields (a maintainer, 2026-12-16, [decision 0296](../../decisions/0296-unknown-fields-are-skipped.md)). This holds for every reader of JSON into a type: `decode`, `decode_value`, `decode_fields` and `items`, a request's body and a response's (14.11), and `ask<T>` (8.4). It must still be JSON, within the limits below. One mistake is caught: a field's own name in the data where the field has JSON names. The call can choose otherwise ([Unknown fields](#unknown-fields)). A type's schema says `additionalProperties: false` all the same, and so does what `ask<T>` sends a provider (8.4): a schema tells a sender what to write, so it lists every field there is, and structured outputs take only closed objects; reading takes what another program, maybe a newer one, did write. `kavach.toml` and the other files Kavach itself reads refuse a key they don't know. In a generic function, `json.decode<T>` of a type parameter is checked where the parameter gets a real type: the call `load<Step>(text)` is the compile error when `Step` holds a function, and so is each call through other generic functions that pass the parameter on. Decoding makes a value only where the code could make it itself: outside its type's module, `json.decode<T>`, `decode_value` and `decode_texts` of a `T` with a private or `pub(read)` field, or of a type private to its module, is a compile error that names the field, wherever the type is inside `T` (10.1); so are `http.get_json<T>` and `read_json` (14.11), `cli.parse<T>` (14.6) and `ask<T>` (8.4). Of a type parameter, `json.decode<T>` and `ask<T>` are checked for this where the parameter gets a real type, as for functions above. Otherwise text from outside could make the key of a sealed value (2.20).

```kavach
// in module `main`, for `pub type SessionKey { n: Int }` of module `session`
const k = json.decode<session.SessionKey>(`\{"n": 1}`)   // compile error: its field `n` is private
```

**`Bytes` in JSON** is base64 text, as Protocol Buffers' JSON and OpenAPI write bytes. Encoding writes the standard alphabet with padding; decoding reads the standard alphabet or the URL-safe one (`-` and `_`), with or without padding, and other text is a `Mismatch` expecting "base64 text". It holds for a bare value as for a field, in lists, dicts and optionals too. Its schema is `{"type": "string", "contentEncoding": "base64"}`. `ask<T>` (8.4) still refuses `Bytes`: models write base64 badly.

```kavach
print(json.of(Bytes([104, 105])))                    // "aGk="
type Blob {
    data: Bytes
}
const b = try json.decode<Blob>(`\{"data": "aGk"}`)   // URL-safe or unpadded reads too
print(b.data)                                        // Bytes(6869)
```

**Dates and times** from `std.time` (14.4) are ISO 8601 text, as their `iso()` writes them: `"2024-01-02"`, `"03:04:05.120"`. A `DateTime` gets a `Z`, `"2024-01-02T03:04:05Z"`: JSON holds it in UTC, as `time.now()` and `time.utc` give it, so other programs read the right moment. Decoding reads the text as `time.parse_date` and `time.parse_time` do, so digits of a second past milliseconds are dropped (`03:04:05.123456` is 123 ms). A `DateTime` may end in `Z`, in an offset, which is turned to UTC (`2024-01-01T02:00:00+05:30` is `2023-12-31T20:30:00`), or in neither. Anything else, such as PostgreSQL's `infinity`, is a problem expecting ``a date such as `2024-01-02` ``, ``a time of day such as `03:04:05` `` or ``a date and time such as `2024-01-02T03:04:05Z` ``. In a schema, a `Date` is `{"type": "string", "format": "date"}`, a `DateTime` has `"format": "date-time"`, and a `Time` has a `"pattern"` (JSON Schema's `time` format needs an offset).

**Periods and UUIDs** are text too, as `p.iso()` and `print` write them: a `Period` (14.4) is `"P1Y2M3DT4H5.5S"`, and a `Uuid` (14.36) is `"0190163d-8694-739b-aea5-966c26f8ad91"`. Decoding reads them as `time.parse_period` and `uuid.parse` do; other text is a problem expecting ``a period such as `P1Y2M3DT4H5.5S` `` or ``a UUID such as `0190163d-8694-739b-aea5-966c26f8ad91` ``. In a schema, a `Period` has `"format": "duration"` and a `Uuid` `"format": "uuid"`.

```kavach
use std.json
use std.time.{Date, DateTime}

type Booking {
    day: Date
    made: DateTime
}

const b = try json.decode<Booking>(`\{"day": "2024-01-02", "made": "2024-01-01T02:00:00+05:30"}`)
print(json.stringify(b))   // {"day":"2024-01-02","made":"2023-12-31T20:30:00Z"}
```

```kavach
const text = `\{"id": 1, "note": "x"}`
const a = try json.decode<Order>(text)                               // `note` is skipped
const b = try json.decode<Order>(text, unknown: JsonUnknown.Refuse)  // Invalid: `note` is no field of `Order`
```

**A type's schema** is a `Json` value a program can read: a record is `{"type": "object", "properties": {...}, "required": [...], "additionalProperties": false}` with its fields in the order they are declared, and an anonymous record (2.14) the same, its fields in the order its type writes them, `Int` and the sized integers are `{"type": "integer"}`, with `"minimum": 0` for the unsigned ones (`UInt8` to `UInt64`), `Float` and `Decimal` `{"type": "number"}`, `Bool` `{"type": "boolean"}`, `String` `{"type": "string"}`, a list `{"type": "array", "items": ...}`, an optional `{"anyOf": [..., {"type": "null"}]}`, a union `{"anyOf": [...]}` of its variants as JSON writes them (for variants that carry values, `{"type": "string", "enum": [...]}` of the texts or `{"type": "integer", "enum": [...]}` of the numbers), a dict with `String` keys `{"type": "object", "additionalProperties": ...}`, and a `Json` value `{}`, which allows any JSON value (for a maintainer's review). A type's doc comment (`///`) becomes its schema's `"description"`, and so does a field's. When both a field and its type have one, the field's comes first in one `"description"`, then the type's: `"How sure the model is. How sure."`. A type with no schema (dicts with other keys, sets, tuples, functions, and `BigInt`, which has no limits: `Int<bits: 256>` has a schema) is a compile error, and so is a record or union holding one, however deep. A record or union that holds itself, directly or through a list, optional or dict (`type Node { next: Node? }`), has no schema either, since it would never end: also a compile error (for a maintainer's review; see 2's open questions). `ask<T>` (8.4) sends dicts and tuples in a shape of its own, as a model answers closed objects only.

```kavach
type Point {
    x: Int
    y: Float
}

print(json.schema<Point>()["properties"])   // {"x":{"type":"integer"},"y":{"type":"number"}}
```

```kavach
/// A place on the map.
type Place {
    /// How far east, in metres.
    x: Int
}

print(json.schema<Place>()["description"])   // "A place on the map."
```

```kavach
type Rates {
    base: String
    rates: {String: Float}
}

const r = try json.decode<Rates>(body)
```

**A function described.** `json.describe(f)` works from `f`'s signature when the program is compiled; when `f` names a function, it gives a constant `FnSchema`, and reading it costs nothing more than reading any value. A web framework uses it, with `json.schema<T>()`, to write an OpenAPI description of its handlers ([decision 0085](../../decisions/0085-function-types-with-errors-and-uses.md)).

```kavach
pub type FnSchema {
    pub name: String
    pub doc: String               // the `///` comment, its lines joined by spaces; "" when it has none
    pub params: [ParamSchema]
    pub result: Json              // the schema of what it returns; {"type": "null"} for nothing
    pub error: Json               // the schema of its error; null when it can't fail
    pub capabilities: [String]    // what it `uses`, written or worked out (8.1)
    pub examples: [String]        // each `example` clause as written (7.6)
}

pub type ParamSchema {
    pub name: String
    pub schema: Json
}
```

```kavach
/// Makes an order.
fn create(o: NewOrder) -> Order ! ApiError uses Db { … }

/// The price of `qty` items.
fn price(qty: Int) -> Int
    example price(3) == 30
{ … }

const d = json.describe(create)
print(d.doc)                     // Makes an order.
print(d.params[0].name)          // o
print(d.capabilities)            // ["Db"]
print(json.describe(price).examples)   // ["price(3) == 30"]
```

A parameter, result or error whose type has no schema (a function, a dict with other keys) is a compile error, as for `json.schema<T>()`.

**A function value described.** Given a function value instead of a name, such as a parameter or an item of a list of handlers, `json.describe(value)` gives `FnSchema?`: the description of the named function the value is, or `none` for a lambda (and for a generic function, which has no one description). It works inside a generic function too, with the types it was called with. A parameter, result or error with no schema (a function, a record holding one, the built-in `Error`) is `{}`, any value, there, so every named function can be described. A framework that is handed its routes as values can describe each one.

```kavach
/// Lists the orders.
fn list_orders() -> [Order] { … }

fn summary(handler: fn() -> [Order]) -> String {
    if let d = json.describe(handler) {
        return d.doc
    }
    "no description"
}

print(summary(list_orders))         // Lists the orders.
print(summary(() => []))            // no description
```

**An array read item by item.** `json.items<T>(source)` reads a JSON array from `source`, a `Stream<Bytes>` such as `fs.chunks` (14.3) or a request's `r.body_chunks()` (14.11) gives, and gives its items as a `Stream<T>` (2.22). Each item is decoded as `json.decode<T>` decodes it, when the stream reaches it, and takes `json.decode`'s named arguments. Only the item being read is in memory, so the array may be of any size: the limits below hold for each item, `max_bytes` included. Text that isn't one array, or an item that isn't a `T`, fails with a `JsonError` at that item, after the items before it were given; the error goes where a failed read goes (2.22). A syntax error inside an item gives its line and column within the item, and a problem's `path` starts at the item (for a maintainer's review).

```kavach
type Order {
    id: Int
    total: Decimal
}

const big = try json.items<Order>(try fs.chunks("orders.json", 65_536)).count(o => o.total > 100.0)
```

**Safe by default.** Text from outside can be hostile, so parsing and decoding have limits, which a call can raise or lower: nesting deeper than `max_depth: 128` (at most 10_000, whatever the call says), text longer than `max_bytes: 64_000_000`, or an object with more than `max_fields: 100_000` fields is an error, not a stack overflow or a memory blow-up. A key that appears twice in one object is an error. Reading a number never rounds it silently: a number a field can't hold is an error, and a method gives `none`. A number whose exponent puts it beyond 10^10_000, or below 10^-10_000, is out of range for `decimal()` and `bigint()` too, so a short text like `1e999999999` can't make a huge value. Invalid escapes, control characters in text and unpaired surrogates are errors too. `NaN`, `Infinity`, hex numbers and the rest of JSON5 are syntax errors, even with `comments: true`.

```kavach
const big = try json.parse(body, max_depth: 1_000)
const flat = try json.parse(body, max_depth: 2)     // a lower limit for a flat document

const doc = try json.parse(`\{"id": 12345678901234567890, "price": 0.1}`)
print(doc["id"].bigint())       // 12345678901234567890
print(doc["id"].int())          // none: too big for Int
print(doc["price"].decimal())   // 0.1, exactly
```

**Fields read from text.** `json.decode_texts<T>(names, texts)` makes a record `T` from one text for each field, as a CSV row, a form or a query string has them, with no `Json` in between: `names` and `texts` are two lists of the same length (a panic otherwise). Each text is read as its field's type reads text (2.1): `Int(s)`, `Float(s)` or `Decimal(s)` for a number, with no spaces around it; `true` or `false` for a `Bool`; and as a JSON string is read for a `String`, a `Char`, a date or a category (a union whose variants have no fields), by its variant's name. A float takes `NaN`, `inf` and `-inf`, as `print` writes them, and a `Float32` is read straight to single precision. A `none` text is `null`: `none` for an optional field. A field not named takes its default, as in `decode`, and the invariants are checked. A text that doesn't fit is a problem at the field's path, expecting `a whole number`, `a number` or `` `true` or `false` ``; anything else is as `decode` says it. A name `T` has no field for is a problem too. `std.table` reads each CSV row this way (14.34) (for a maintainer's review).

`json.encode_texts(value)` is the reverse: each field of the record `value`, in the order written, as `print` writes it (1.11), so `decode_texts` reads it back: `0.1` for a `Float32`, `NaN`, `inf`, `-0.0`, a date as ISO 8601, a category as its variant's name. A field that is `none` gives `none`, and a `secret` field (2.11) `"<secret>"`. A value that is not a record gives one text, its own. `std.table` writes each CSV row this way (for a maintainer's review).

```kavach
type Reading {
    sensor: String
    value: Float32
    ok: Bool = true
}

const r = try json.decode_texts<Reading>(["sensor", "value"], ["a7", "0.1"])
print(json.encode_texts(r))            // ["a7", "0.1", "true"]
```

**Fields read from `Json` values.** `json.decode_fields<T>(names, values)` makes a record `T` from a `Json` value for each field, as a database row has them, with no object to build first: `names` and `values` are two lists of the same length (a panic otherwise). It reads them as `json.decode_value<T>` reads an object with those fields, so defaults, problems, invariants and `unknown:` are as there. A name given twice is a problem at that name, expecting `one value for this field`, and nothing more is read, as a key given twice in JSON text is an error.

```kavach
type Row {
    id: Int
    name: String
}

const r = try json.decode_fields<Row>(["id", "name"], [json.of(7), json.of("pen")])
print(r)    // Row(id: 7, name: "pen")
```

A `JsonError` says what went wrong and where:

```kavach
type JsonError = Syntax(line: Int, column: Int, message: String) |
    TooDeep(limit: Int) |
    TooLarge(limit: Int) |
    DuplicateKey(key: String, line: Int, column: Int) |
    Invalid(problems: [JsonProblem])

pub type JsonProblem {
    pub path: String
    pub expected: String
}
```

`Invalid` comes from decoding, and lists **every** problem in the document, in its order, not only the first, so a service can answer with all of them at once ([decision 0086](../../decisions/0086-decoding-reports-every-problem.md)). Each problem's `path` is where in the document (`items[2].price`, `""` for the whole), and `expected` what the type wanted there, naming the field's type where a number doesn't fit it: ``a whole number that fits `UInt8` `` for `300` in a `UInt8` field.

A decoded value is checked against its types' `invariant`s (7.3), as any value is when it is made. Text from outside breaking one is not a mistake in the program, so it is a problem too, not a panic: its `path` is the record's, and `expected` is ``invariant `qty > 0` ``. The invariants are checked once every value has the right shape: until then, the problems are those of shape.

```kavach
type Item {
    name: String
    qty: Int

    invariant qty > 0
}

const text = `[\{"name": 5, "qty": 1}, \{"qty": 2}]`
const items = json.decode<[Item]>(text) catch e => match e {
    JsonError.Invalid(problems) => {
        for p in problems {
            print(`{p.path}: {p.expected}`)      // [0].name: text
        }                                        // [1]: a field `name`
        []
    }
    _ => [],
}
const none_left = json.decode<[Item]>(`[\{"name": "pen", "qty": 0}]`) catch e => {
    print(e)    // Invalid(problems: [JsonProblem(path: "[0]", expected: "invariant `qty > 0`")])
    []
}
```

### JSON names

Web data uses names a Kavach field can't have: `userId` (fields use `snake_case`, 1.5), `type` (a keyword, 1.6), `content-type`. Two ways to write give a field another name in JSON ([decision 0290](../../decisions/0290-json-names-of-fields.md)). Nothing is renamed unless the type says so.

- `kind: String as "type"` names one field. The name goes after the field's type and before its default. It may be several, `as "userId" | "user_id"`: [reading takes any of them, writing uses the first](#several-names-for-one-field).
- `json camel`, before a record's `{`, names every field of the record in camelCase: `user_id` is `userId`. A field's own `as` wins over it.

```kavach
use std.json

/// A payment event, as the web service sends it.
type Event json camel {
    event_id: String
    user_id: Int
    created_at: String
    kind: String as "type" = "unknown"
    content_type?: String as "content-type"
}

fn main() ! JsonError {
    const body = `\{"eventId": "ev_1", "userId": 42, "createdAt": "2026-12-16", "type": "paid"}`
    const e = try json.decode<Event>(body)
    print(e.user_id)                           // 42
    print(e)                                   // Event(event_id: "ev_1", user_id: 42, created_at: "2026-12-16", kind: "paid", content_type: none)
    print(json.stringify(e with { user_id: 7 }))
    // {"eventId":"ev_1","userId":7,"createdAt":"2026-12-16","type":"paid","content-type":null}
}
```

In code the field is always `user_id`: only JSON sees the other name, both when reading and when writing. The JSON names are the only ones JSON has for the field: `user_id` in the data is then a field the type doesn't have, and a mistake that reading catches ([Unknown fields](#unknown-fields)).

**The camelCase rule.** Each `_` between two parts of a name goes, and the first character after it becomes a capital. Everything else stays as it is.

| Field | With `json camel` | |
|---|---|---|
| `id` | `id` | |
| `user_id` | `userId` | |
| `created_at_ms` | `createdAtMs` | |
| `user_url` | `userUrl` | An acronym is a word like any other. For `userURL`, write `user_url: String as "userURL"` |
| `line_2`, `line2` | `line2` | A digit has no capital. Both in one record are an error, as they have one name |
| `x_1_y` | `x1Y` | |
| `a__b` | `aB` | A run of `_` counts as one |
| `_id`, `type_` | `_id`, `type_` | A `_` at the start or the end stays |

**Rules.**

- **A name is text in quotes,** fixed when compiling, and not empty. Two fields of one record or variant that share a JSON name are a compile error, and so is one name written twice for a field.
- **A union variant's field** takes `as` too: `Paid(order_id: Int as "orderId")`. `json camel` goes on a record only. A variant's own name isn't changed: one without fields may carry the text to write (2.6).
- **`json camel` is for the record it is on.** A record inside it has its own names, or its own `json camel`. A generic record is named once, for every type argument.
- **An anonymous record** (2.14) has no other names: declare a type to give them.
- **Types made from a record** (2.24) keep its JSON names: `User without password`, `User only user_id` and `partial User` read and write `userId`. The names are part of such a type: where they differ from the fields', a record built elsewhere as `(user_id: Int)` doesn't fit it. A literal does.
- **Everything else stays:** a `secret` field is written `"<secret>"` under its JSON name, a private field can't be filled from outside its module whatever its name, a key given twice is an error, and unknown fields are skipped or refused as above.

```kavach
type Item {
    item_id: Int as "itemId"
    id: Int as "itemId"        // compile error: `item_id` and `id` have the same JSON name, `itemId`
}
```

**Where JSON names are used.**

| Place | The name used |
|---|---|
| `json.decode`, `decode_value`, `items` | Any of the JSON names |
| `json.of`, `stringify`, `schema`, `describe` | The first JSON name |
| `json.decode_fields` (a database row), `json.decode_texts` (a CSV row, a form) | Any of the JSON names, in `names` |
| `std.http`'s `get_json`, `read_json` and JSON responses (14.11) | Any for reading, the first for writing |
| `ask<T>` (8.4) | The first, in the schema the model is sent; any, in its answer |
| A library's values that cross as JSON (10.10), and a plugin's (8.10) | Any for reading, the first for writing |
| `std.table` (14.34) | The first JSON name heads the column in a CSV and in `columns()`; a CSV that is read may use any; `t["name"]` takes the field's name |
| An agent's journal (8.5), `spawn process` (9.8) | The field's own name: giving a type JSON names doesn't break a run that waits to go on |
| `print`, the audit log (8.6), log fields (14.12), `members()` (14.32), `cli.parse` (14.6) | The field's own name |
| gRPC (14.14) | None: Protocol Buffers sends a field's number. A field may have a JSON name |
| `kavach.toml` | Not read by `std.json`: its settings keep their names |

**Errors** use the name in the data, which is the one a person looks for, and then say the field. When the data has a name that is nearly the field's, the problem shows how to give it:

```kavach
type User {
    user_id: Int
}

type Account json camel {
    user_id: Int
}

match json.decode<Account>("{}") { ok(_) => {}, err(e) => print(e) }
// a field `userId` (`user_id`)
match json.decode<Account>(`\{"userId": "x"}`) { ok(_) => {}, err(e) => print(e) }
// at `userId`: a whole number that fits `Int` (`user_id`)
match json.decode<User>(`\{"userId": 1}`) { ok(_) => {}, err(e) => print(e) }
// a field `user_id`; the data has `userId`: write `user_id: … as "userId"`, or `json camel` before the `{` of its type
match json.decode<User>(`\{"userId": 1}`, unknown: JsonUnknown.Refuse) { ok(_) => {}, err(e) => print(e) }
// at `userId`: no field of this name; for `user_id`, write `user_id: … as "userId"`, or `json camel` before the `{` of its type; and at ``: a field `user_id`
```

### Unknown fields

A field in the data that the type doesn't have is an *unknown field*. What reading does with it is the developer's choice: each reader of `std.json` takes `unknown:` ([decision 0306](../../decisions/0306-unknown-fields-are-the-developers-choice.md)).

| `unknown:` | An unknown field is |
|---|---|
| `JsonUnknown.CheckNames`, the default | skipped, but a field's own name in the data in place of its JSON name is a problem |
| `JsonUnknown.Ignore` | skipped, whatever it is |
| `JsonUnknown.Refuse` | a problem at its path, expecting "no field of this name", so a misspelled or smuggled one is caught |

`CheckNames` catches data that would be lost without a word. It is a problem when all of these hold: the data has a field's own name, that isn't a JSON name of any field, and the data has none of the field's JSON names. The field may be optional, have a default or be required, and its value may be anything, `null` too. The problem is at the record, and there is one for the field, not two.

```kavach
type User json camel {
    user_id: Int? = none
}

print(json.decode<User>(`\{"user_id": 1}`) catch e => e)
// a field `userId` (`user_id`); the data has `user_id`: write `user_id: … as "userId" | "user_id"` to read both, or decode with `unknown: JsonUnknown.Ignore` to skip it
print(try json.decode<User>(`\{"user_id": 1}`, unknown: JsonUnknown.Ignore))   // User(user_id: none)
print(try json.decode<User>(`\{"user_id": 1, "userId": 2}`))                   // User(user_id: 2)
```

- A reader that takes no `unknown:` uses the default: `http.get_json`, `read_json`, `ask<T>` (which asks again), a library's arguments and a plugin's values. `json.decode_texts` refuses, as a CSV does unless it is given `CsvUnknown.Ignore` (14.34).
- **An inline union** (2.6) is read as its first member with every field. When there is none, a member that would fit but for such a name is that problem, and no other member is taken in its place; otherwise it is the first member that fits with the others skipped.
- **An agent's journal** and `spawn process` use the field's own names, so nothing is checked there and an old journal is read as before.

### Several names for one field

```kavach
type User {
    user_id: Int? as "userId" | "user_id"
}

print(try json.decode<User>(`\{"user_id": 7}`))   // User(user_id: 7)
print(json.stringify(User(user_id: 7)))           // {"userId":7}
print(json.decode<User>(`\{"userId": 7, "user_id": 7}`) catch e => e)
// at `user_id`: one value for `user_id`; the data has `userId` too
```

- Reading takes any of the names, and writing uses the first. The field's own name is one only when it is written.
- Data with two of them at once is a problem at the second, whatever `unknown:` says, even when their values are equal: nothing says which to keep.
- `as` wins over `json camel` for all of them: write the camelCase name too when it should stay.
- `json.schema` lists the first as the property, with all of them in `"x-names"`, a note for a program that reads the schema; `ask<T>` sends a model the first alone.
- Types made from a record (2.24) keep all of a field's names, and are the same type only when those are the same, in the same order.

### Deep and large values

No JSON, read or written, crashes a program (3.8, 5.6).

- **Reading** text past a limit gives a `JsonError`: `TooDeep` for nesting, `TooLarge` for size. So does text cut off in the middle, however deep. A problem deeper than 2,000 bytes of path shows the start of its path, then `…`.
- **JSON text inside JSON text** is only text to the outer document. Each level is read by a call of its own, with that call's limits.
- **Writing** has no nesting limit of its own: `json.stringify` and `json.of` take any value the stack has room for, which is hundreds of thousands of levels. A value nested deeper is a panic, `stack overflow`, as it is to print, compare, hash or copy one. Letting go of a value works at any depth.
- **JSON text has at most 1 GB**, as other text made in one go (5.6). A longer one is a panic, `out of memory: JSON text of more than 1 GB`, before the text takes more memory, also for a small value that uses one part many times over. `json.of` has the same limit, on the text its `Json` would have. Write such a value in parts, one at a time, to a file or a response, and read it back with `json.items`.

Work on a value that may be too deep or too large goes in a task: `wait` gives the panic as an error (9.1), and the program goes on.

```kavach
fn text_of(doc: Json) -> String {
    json.stringify(doc)
}

const text = (spawn text_of(doc)).wait() catch e => {
    print(e)    // panicked: out of memory: JSON text of more than 1 GB: …
    "null"
}
```

When the machine itself has no memory left, the whole program ends, task or not (5.6). A program that reads data from outside keeps far from that with `max_bytes` and `json.items`.
