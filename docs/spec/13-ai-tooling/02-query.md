# 13.2 Ask the compiler, don't read files: `kavach query`

The compiler knows exactly what every name refers to. Questions get exact answers, one line per hit, with no surrounding noise:

```
kavach query callers orders.total_paid      # who calls it
kavach query callers Order.total            # a method: each call the compiler knows is of it
kavach query uses Payments                  # every function that can touch Payments
kavach query fails BankError                # every function that can fail with it
kavach query type Order                     # fields, variants, methods, invariants
kavach query type String                    # a built-in type's members
kavach query type total:12                  # a variable's type at line 12, narrowed where `is` narrows it
kavach query find refund                    # names containing "refund"
```

`callers` and `find` have short forms, `kavach u` and `kavach f`. Each hit is a line that starts with a place (13.13), ready for `read` or `edit`:

```
kavach u orders.total_paid
billing:14 in invoice: const total = orders.total_paid(list)
report:8 in daily_total: orders.total_paid(today)

kavach f refund
billing:20-31 fn refund
orders.test:4-9 test "a refund is paid once"
```

- **`callers`** gives every use the compiler knows of: calls, a field read, set, or named as an argument, a type in a signature. A long line is cut to what stands around the use. For a module, `kavach u orders` or `kavach u std.http`, it gives the `use` lines that bring it, or something of it, in.
- **`find`** gives declarations, variables, constants and tests, in programs with errors too. A name that is the text comes first, then names that contain it, with tests last. A module of that name comes before them. `--comments` looks in the text of comments instead.
- **A text with one of `^ $ | * + [ \` in it is a pattern** too, a regular expression whatever the case of letters, so that a name many others contain costs few lines: `kavach f "^total$"`, `kavach f "^(read|write)_"`, `kavach f "^Order\."`. It is tried on the name alone, and with a `.` in it on the whole name, its type's first. `--comments` and `kavach output --find` (13.14) take patterns as well.
- **`fn total` and `total()`** mean `total`, here and as a place (13.13).
- **A file or folder** after the name keeps the answer to what is in it.
- **A list stops after 50 hits** and says how many are left; `--all` gives them all.

A function can fail with `BankError` when its signature says `! BankError`, or when it says `! Error` (any error, spec 5.5) and passes one on with `try`. `fails` lists both kinds.

A text search finds the word "refund" in comments, strings and unrelated names, and the assistant then reads files to sort them out. A query finds only the definitions and real references.

`kavach query tokens --format json <files or folders>` tells tools outside an editor (a docs site's code samples) where each name comes from, as the editor colors it. It prints one JSON line per file. Each token is `[line, column, length, type, [modifiers]]`: the line counts from 0, and the column and length count UTF-16 code units, as the editor protocol does. The types and modifiers are the language server's: a module brought in with `use` is a `namespace`, and what is used through it is `imported`; a built-in method is a `method` that is `defaultLibrary`. Inside a tagged literal whose tag names a `language` the server knows (10.15), the text's parts are `keyword`, `string`, `number`, `comment` and `property` tokens. A file that doesn't compile gives its first error instead. A file inside a project brings the project's modules with it, as `kavach check` does.

```
kavach query tokens --format json src
```

```
{"file":"src/main.kav","tokens":[[3,10,6,"namespace",["imported"]],[3,17,5,"function",["imported"]]]}
{"file":"src/orders.kav","tokens":[[1,7,3,"method",["defaultLibrary"]]]}
```
