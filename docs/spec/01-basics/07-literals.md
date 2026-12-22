# 1.7 Literals

| Kind | Examples |
|---|---|
| Integer | `42`, `1_000_000`, `0xff` (hex), `0o644` (octal), `0b1010` (binary) |
| Float | `3.14`, `1e9`, `2.5e-3` |
| Bool | `true`, `false` |
| Char | `'a'`, `'日'`, `'\n'` |
| String | `"C:\temp\{name}"`: exactly what is written, on one line |
| Template | `` `Hello, {name}!` ``: fills in `{…}` and reads escapes; the one form for text over lines |
| Empty optional | `none` |
| Infinity | `infinity`, `-infinity` (below) |

Number literals take their type from context. `const price: Decimal = 499.99` is an exact decimal, not a float, and so is `Decimal(499.99)`, a number written straight inside the conversion (2.1). Without context, integers are `Int` and decimals are `Float`. A whole number is also taken as a float where one is expected or beside one, as in `1 + 1.50` (2.1).

A variable with no written type is such a place without context: a `let`, as a `const`, keeps its literal's own type, and a later use doesn't decide it (in a `gpu fn`, `Int32` and `Float32`, 15.1) ([decision 0268](../../decisions/0268-written-numbers-and-typed-variables.md)). To make it another number type, write the type:

```kavach
fn total(price: Decimal) -> Decimal {
    const rate = 1.5
    price * rate                  // error: `rate` is a `Float`: write `const rate: Decimal = 1.5`
}

fn total_fixed(price: Decimal) -> Decimal {
    const rate: Decimal = 1.5     // fine: the literal is a `Decimal`
    price * rate
}

fn sum(prices: [Decimal]) -> Decimal {
    let total: Decimal = 0        // `let total = 0` would be an `Int`
    for p in prices {
        total += p
    }
    total
}
```

So a line added later never changes what an earlier one gives. If `price * rate` could make `rate` a `Decimal`, the line before it would print `0.3`:

```kavach
fn main() {
    let rate = 0.1                // a `Float`
    print(rate + 0.2)             // 0.30000000000000004, whatever comes after
    let exact: Decimal = 0.1
    let price: Decimal = 2.50
    print(price * exact)          // 0.250
}
```

The same holds for every name that gets a written number. A number takes a type from the statement it is in, and what is still open at its end is an `Int` or a `Float`. A name bound inside a statement is settled before the lines that use it: a loop's variable, a name in a pattern, a lambda's parameter.

```kavach
fn split(owed: Decimal) {
    for amount in [100, 50] {     // `amount` is an `Int`
        print(amount / 3)         // 33, then 16, whatever comes after
        print(owed + amount)      // error: write `owed + Decimal(amount)`, or `const amounts: [Decimal] = [100, 50]` above
    }
    let found = []                // an empty list takes its type from how it is used
    found.push(7)                 // the first number settles it: a `[Int]`
    found.push(owed)              // error: a `Decimal` in a list of `Int`s
}
```

A minus written before a number literal, whole or with a point, belongs to it, so the smallest value of each type can be written: `const low: Int8 = -128`, though `128` alone doesn't fit `Int8`, and `-9223372036854775808` is the smallest `Int`.

A string literal of exactly one character is a `Char` where a `Char` is expected: `s[0] == "h"` ([2.1](../02-types/01-built-in-types.md#21-built-in-types)).

### Plain strings and templates

Text in quotes is exactly what is written, on one line: no escapes, and nothing filled in ([decision 0131](../../decisions/0131-plain-strings-and-backtick-templates.md)). Paths and regular expressions need nothing special. Text that holds a `"`, as JSON almost always does, or goes over lines, is written in backticks, with `\{` for each brace (`` `{"id": 7}` `` would fill in a value).

```kavach
const path = "C:\temp\{name}"          // these characters, backslashes and braces too
const pattern = "\d+\.\d+"
const digits = "\d{3}"                 // the 5 characters as written
```

Text in backticks is a **template**: any expression inside `{}` is filled in, and escapes are read.

```kavach
print(`Order {order.id} costs {order.amount}`)
print(`first\nsecond\ttab \u{1F600}`)
print(`a literal \{ brace and a \` backtick`)
```

- Escapes in a template: `\n`, `\r` (a carriage return, as protocols that end lines with `\r\n` need), `\t`, `\\`, `` \` ``, `\{`, `\u{1F600}`. A `Char` reads the same escapes, and `\'` for the quote itself: `'\n'`, `'\''`.
- An escape a template or a `Char` doesn't know, such as `` `a\qb` `` or `'\q'`, is a compile error with the code `syntax` (13.6) that lists the escapes.
- In a template, a `{` must close on its own line.
- A string in quotes that looks like it wanted a template gets a warning that says to write it in backticks: `"Hello, {name}"` when `name` is a name in scope there, and `"a\nb"` when every backslash is `\n`, `\t` or `\r` and the text isn't a Windows path; `"…"` holding braces or backslashes meant as text needs nothing.
- Other languages' ways to fill in a value get the same warning, with the Kavach form: `"$name"` and `"\(name)"` in quotes, when `name` is a name in scope there, and `` `${name}` `` in a template, which fills in `name` but also writes the `$`.

```kavach
print("Hello, $name")      // warning: write `Hello, {name}` in backticks
print(`Total: ${total}`)   // warning: `$` is written too; write `Total: {total}`
```
- Another language's quotes are compile errors that show the text as Kavach writes it: a quote escaped in quotes, `"{\"id\": 7}"`, and text in single quotes, `'{"id": 7}'`, which hold one `Char`. `"C:\"` is whole, as its backslash is a backslash.
- `r"…"` and Python's `f"…"` are compile errors that say what to write: a quoted string is raw already, and a template is written in backticks.

### Text over lines

Text over lines is written only in backticks ([decision 0143](../../decisions/0143-text-over-lines-in-backticks.md)). A template whose text starts on the line after its opening backtick spans lines:

- The line break right after the opening backtick is left out. So is the one right before the closing backtick, when that backtick is on a line of its own.
- Then the common leading indentation is removed: the smallest indentation of the lines that hold text. A line indented deeper keeps the rest of its indentation.
- The indentation removed must be the same characters on every line that holds text, as in Swift and C#: tabs or spaces both work. A line whose indentation starts with other characters than most lines' is a compile error at that line that says what it has and what the others have: "this line's indentation uses a tab where the text's other lines use a space".
- Empty lines stay. A line of only spaces or tabs doesn't count when the common indentation is found, and loses as much of it as it has.
- It is a template like any other: `{…}` is filled in and escapes are read, so `\{` writes a brace, `` \` `` a backtick and `\\` a backslash. `"` and `'` need no escape.
- After a tag declared without `param` (10.15), `{` and `}` are text, not `{…}` to fill in: `` css`…` `` holds CSS as written, braces and all. Escapes are still read.
- A template whose text starts on the same line as its opening backtick stays on that line: a line break in its text is a compile error that says to start the text on the line after the backtick.
- `"""…"""` is a compile error that shows the backtick form: write the text in backticks, with `\{` for a brace, `` \` `` for a backtick and `\\` for a backslash. So is a tagged `sql"""…"""` (10.15), which is written `` sql`…` ``.

```kavach
const text = `
    first
      second
    `
// text is the two lines "first" and "  second"

const body = `
    \{"name": "{name}", "tags": ["a", "b"]}
    `
// with name "Ana", body is {"name": "Ana", "tags": ["a", "b"]}

const mixed = `
    first
	second
    third
    `
// error at `second`, indented with a tab: "this line's indentation uses a tab where the text's other lines use a space"
```

### Infinity

`infinity` is a `Float`: the same value as `math.inf` (14.5). Where a `Float32` is expected, it is a `Float32`: `const top: Float32 = infinity`. `-infinity` is minus infinity. It prints as `inf`, and `x == infinity` gets no warning about rounding (1.8), as an infinity is exact.

```kavach
let nearest = infinity
for d in distances {
    if d < nearest { nearest = d }
}
print(infinity > 1e308)              // true
print(-infinity)                     // -inf
let limit: Int = infinity            // error: `infinity` is a `Float`, and whole numbers have no infinity
```

- Whole numbers have no infinity. "No limit" for a whole number is an optional that is `none` (2.7).
- As the end of a range, `0..infinity` is a range that never ends, which only a `for` counts (1.8, 4.4).
