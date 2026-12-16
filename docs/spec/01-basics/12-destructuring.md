# 1.12 Destructuring

`const`, `let` and the name of a `for` can take a value apart, as JavaScript does, with Kavach's types ([decision 0037](../../decisions/0037-destructuring-as-javascript-does.md)). Tuples do it by position (2.3); lists by position; records by field name.

```kavach
const [first, second] = scores            // first: Int?, second: Int?
const [low = 0, high = 100] = limits      // low: Int, high: Int
const [head, ...rest] = names             // head: String?, rest: [String]
const [_, second_name] = names            // `_` skips an item
const [two, three] = [2, 3]               // two: Int, three: Int

const { name, age: years } = user         // name: String, years: Int
const { city = "unknown" } = address      // city is `String?` in the record: String here
```

- **A list** may be shorter than the pattern: a name with no item gets `none`, so its type is `T?`. With a default (`= value`), the name gets the default instead, and its type is `T`. An item that is there but `none`, in a list of `T?`, gets the default too. Items after the pattern are ignored.
- `...rest` (last only) gets the items after the others, as a list: empty when there are none.
- When the value is a list literal with an item for every name (`[2, 3]`), or a `const` set to one, no name can be missing, so the names have the items' own types: with `const sizes = [2, 3]`, `const [small, large] = sizes` gives two `Int`s.
- **A record** is taken apart by field name; `age: years` names the variable differently. A field the record doesn't have is a compile error. A default fills a field of type `T?` when it is `none`, giving a `T`.
- **A dict** is taken apart by key, its pattern written in braces like a dict literal (2.2): `"anna": a` reads key `"anna"` into `a`; a bare name is the key spelled like it (`port` reads `"port"`), as in JavaScript's `{ port }`. A key may be missing, so a name is `V?`, or `V` with a default. A bare name or `name: …` is a text key; other keys are written as literals (`7: seven`). Whether braces take apart a record or a dict, the value's type says. A dict pattern in brackets, `["anna": a]`, is a compile error that says to write braces.

```kavach
const {"anna": a, "liam": r} = ages       // a: Int?, r: Int?
const {host: server, port = 8080} = settings   // server: String?, port: Int
```

- Patterns nest: an item, a dict value, a field or a tuple's part can be taken apart in turn, by a list, dict, record or tuple pattern in its place.

```kavach
const [first, [x, y]] = pairs             // pairs: [[Int]]; x and y are Int?
const [_, [low = 0, high = 0]] = pairs    // low and high are Int
const { home: { city } } = user           // home: Address, so city: String
const {config: {port = 8080}} = settings  // settings: {String: {String: Int}}
const (id, [least = 0, most = 0]) = row   // row: (Int, [Int])
const [(key, count) = ("", 0)] = entries  // entries: [(String, Int)]; key is a String
```

- When the part a nested pattern takes apart may be missing (a list item, a dict value, a `T?` field), every name inside it is `none` when it is, so their types are optional, unless they have defaults. A part with a default of its own (`[x, y] = [0, 0]`) is never missing.
- With `let`, the names are variables; with `const`, they never change.
- **In a `for`** (4.4), the pattern takes each item apart by the same rules, so a list's item may be missing there too (a maintainer, 2026-12-16):

```kavach
for [name, port = "80"] in rows { … }     // rows: [[String]]; name: String?, port: String
for {title, author: {city}} in books { … }
for (region, {total}) in by_region { … }  // a dict's key, and its record's field
```

- To set variables that already exist from a tuple, use tuple assignment (1.14): `(low, high) = (high, low)`.
- **A record pattern with its type's name** (4.3) takes a record apart as `{ … }` does, by place or by field name, never both in one pattern (4.3): `const Point(x, y) = p`. It works in `const`, `let`, `for` and `if let` (4.2), and inside a tuple pattern, as every value of the type fits it. Not inside a list pattern, whose items may be missing: there, take the record's fields with `{ … }`. Each field's own pattern must fit every value too.
- **A pattern that may not match** can't go in `const`, `let`, `for` or `if let`: a union variant, a literal, a range, `none`, `ok(…)` or `err(…)`, or a record pattern on a value that may be `none`. Each is a compile error that says to use `match`, which says what happens when the value doesn't fit. The same holds inside a tuple or a record pattern (`wrong-place`, 13.6). A part of a tuple pattern takes no default: a tuple always has all its parts.

```kavach
const Point(x, y) = p                     // x and y are p's fields
for (i, Point(x: a, y: b)) in points.enumerate() { … }

const Shape.Circle(radius) = s            // error: `s` may be another shape: use `match`
const Point(x: 0, y) = p                  // error: `x` may not be 0
const (n, 5) = pair                       // error: the second item may not be 5
```
