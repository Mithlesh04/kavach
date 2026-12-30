# 1.11 How values are printed

`print` and `{}` in strings show a value much as you would write it in code. Text inside a list or a record is quoted, so each item stands apart. Two things are not: a type's own display form is printed as its author wrote it, also inside a list, and a value printed alone has no quotes, so the `String` `"k"` and the `Char` `'k'` both print `k`.

| Value | Printed as |
|---|---|
| `Int` | `42`, `-7` |
| `Float` | Shortest form that reads back exactly, always with a `.` or an exponent: `7.0`, `0.1`, `1e21`. A float of 10^16 or more, or below 10^-5 but not 0, is written with an exponent, with a `-` only for a negative power: `1e16`, `1.5e-6`; others with a point: `1234567.0`, `0.00001`. The infinities and not-a-number print as `inf`, `-inf` and `NaN`, and negative zero as `-0.0`. A `Float32` prints the same way |
| `Decimal` | All its digits, keeping its scale: `499.00` prints `499.00` |
| `Bool`, `Char` | `true`, `日`; a `Char` inside a collection or record is quoted, with the escapes of a `String`, but `\'` for its own quote and a plain `"`: `'k'`, `'\t'`, `'\''`, `'"'` |
| `String` | The text itself; inside a collection or record it is quoted: `"Anna"`. There it shows as written, accents and other combining marks too; only `"`, `\`, line breaks (`\n`, `\r`), tabs (`\t`), and control and invisible characters (`\u{200b}`) are escaped. A `StrView` or a `TextBuilder` (2.18) prints as a `String` does |
| `Bytes` | Its bytes in hexadecimal, everywhere: `Bytes(6869)`, and `Bytes()` when empty (2.13) |
| `Json` | Compact JSON, everywhere, with no quotes of its own: `[{"id":7}]` is a list of one `Json` object (2.12) |
| Optional | The value, or `none` |
| List, map, tuple | `[1, 2]`, `{"anna": 31}`, `(200, "OK")`; an empty map is `{:}` |
| Set | `Set.of(1, 2)` |
| Range | Its start and the end it leaves out: `0..=4` prints `0..5`. When that end doesn't fit the type, as for a range up to the largest value, it prints with `..=`: `250..=255` of `UInt8` prints `250..=255` |
| Record | `User(name: "Anna", age: 31)`, the type's name alone, with no module; a record with no fields, its name alone, as a variant with none: `Ready` (for a maintainer's review) |
| Union variant | `Paid`, `TooLarge(value: 200)` |
| Secret field | `<secret>` |
| Function or lambda | `<function>` |
| `Shared`, `Weak`, `Task`, `Tasks`, `Sender`, `Receiver` | The type's name in angle brackets, never what it holds: `<Shared>`, `<Task>`. |
| A record's field that holds a `Stream` (2.22) | `<Stream>`, whatever it reads from: nothing is read |
| `Tensor` (14.33) | As a record: `Tensor(shape: [2], items: [1.0, 2.0])` |

A type can choose its own form by implementing the `Display` interface (`fn display(self) -> String`). It shows in that form everywhere a value is shown: `print`, interpolation, `String(v)`, and inside lists, dicts, tuples and other records.

```kavach
print([1e16, 0.00001, 0.000001])       // [1e16, 0.00001, 1e-6]
print(['a', '\t', '\''])               // ['a', '\t', '\'']
const top: UInt8 = 255
print(250..=top, 0..=4)                // 250..=255 0..5
print(Shared(5))                       // <Shared>
```
