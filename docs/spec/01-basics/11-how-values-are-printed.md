# 1.11 How values are printed

`print` and `{}` in strings show a value the way you would write it in code, so output is never ambiguous:

| Value | Printed as |
|---|---|
| `Int` | `42`, `-7` |
| `Float` | Shortest form that reads back exactly, always with a `.` or an exponent: `7.0`, `0.1`, `1e21`. The infinities and not-a-number print as `inf`, `-inf` and `NaN` |
| `Decimal` | All its digits, keeping its scale: `499.00` prints `499.00` |
| `Bool`, `Char` | `true`, `क`; a `Char` inside a collection or record is quoted: `'k'` |
| `String` | The text itself; inside a collection or record it is quoted: `"Asha"`. There it shows as written, accents and other combining marks too; only `"`, `\`, line breaks (`\n`, `\r`), tabs (`\t`), and control and invisible characters (`\u{200b}`) are escaped |
| Optional | The value, or `none` |
| List, map, tuple | `[1, 2]`, `{"asha": 31}`, `(200, "OK")`; an empty map is `{:}` |
| Set | `Set.of(1, 2)` |
| Record | `User(name: "Asha", age: 31)` |
| Union variant | `Paid`, `TooLarge(value: 200)` |
| Secret field | `<secret>` |
| Function or lambda | `<function>` |

A type can choose its own form by implementing the `Display` interface (`fn display(self) -> String`). It shows in that form everywhere a value is shown: `print`, interpolation, `String(v)`, and inside lists, dicts, tuples and other records.
