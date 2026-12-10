# template

Text in backticks is a **template**: any expression inside `{…}` is filled in, shown as `print` shows it, and the escapes `\n`, `\r`, `\t`, `\\`, `` \` ``, `\{` and `\u{…}` are read. A `{` must close on its own line. A template whose text starts on the line after its opening backtick spans lines: the line breaks at both ends and the common indentation are removed, and empty lines stay. Text in quotes is never a template. Spec [1.7](../../../../docs/spec/01-basics/07-literals.md#plain-strings-and-templates), [decision 0131](../../../../docs/decisions/0131-plain-strings-and-backtick-templates.md), [decision 0143](../../../../docs/decisions/0143-text-over-lines-in-backticks.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fill-in-a-name](basic-fill-in-a-name.kav) | basic | positive | `` `Hello, {name}!` `` |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | on one line, over lines, expressions inside, an `if` inside, a tab escape, an escaped brace |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | a `const`, arithmetic, a call, a method's result, an `if`, a `match`, a template inside |
| [types.cases.toml](types.cases.toml) | types | positive, 11 rows | `Int`, `Float`, `Decimal`, `Bool`, `Char`, `String`, a list, a dict, `none`, a tuple, `Bytes`, each as `print` shows it |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | in another template, a list literal, a comparison, a computed dict key, a `match` value |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | then `upper`, `split`, `len`, `replace`, `lines` |
| [places.cases.toml](places.cases.toml) | places | positive, 5 rows | a module constant, a function's result, a lambda, a `match` arm, a `for` loop |
| [mix-stock-report-with-optionals](mix-stock-report-with-optionals.kav) | mix | positive | report lines over a dict of optionals, in `match` arms with a guard and `??` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, only a value, an emoji escape, an escaped brace and backtick, JSON braces, Devanagari, 5 000 characters |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 3 rows | a name not in scope, a call that gives nothing, a template where an `Int` goes |
| [recipes-a-receipt-over-lines](recipes-a-receipt-over-lines.kav) | recipes | positive | a receipt over lines with an empty line |
| n/a | layout | | a template's line breaks are its text, so the tool makes no layout variants of it; the forms over lines are in [forms.cases.toml](forms.cases.toml) and the conformance tests below |
| n/a | fails | | filling in a template fails in no way while running (1.7); a value's own `display` (2.16) is that method's case |
| n/a | stages | | a template is read when compiling and filled in the same way at every stage |

Lengths of templates with escapes are in [string/literals.cases.toml](../../string/literals.cases.toml), and an unknown escape in [string/literals-unknown-escape](../../string/literals-unknown-escape.kav). Habits from other languages, `${…}`, `f"…"` and `"""…"""`, are in [habits](../../habits/README.md). A secret filled in is refused: [env/misuse-secret-in-a-template](../env/misuse-secret-in-a-template.kav). Tagged templates are in [literal](../literal/README.md).

Already conformance tests: [a-quoted-string-that-looks-like-a-template-warns](../../../conformance/01-basics/a-quoted-string-that-looks-like-a-template-warns.kav), [a-template-spans-lines](../../../conformance/01-basics/a-template-spans-lines.kav), [a-template-over-lines-drops-common-indentation](../../../conformance/01-basics/a-template-over-lines-drops-common-indentation.kav), [a-template-over-lines-keeps-empty-lines](../../../conformance/01-basics/a-template-over-lines-keeps-empty-lines.kav), [a-template-over-lines-is-indented-the-same-way](../../../conformance/01-basics/a-template-over-lines-is-indented-the-same-way.kav), [a-template-over-lines-may-be-indented-with-tabs](../../../conformance/01-basics/a-template-over-lines-may-be-indented-with-tabs.kav), [a-template-over-lines-reads-escapes](../../../conformance/01-basics/a-template-over-lines-reads-escapes.kav), [a-template-on-its-backticks-line-stays-there](../../../conformance/01-basics/a-template-on-its-backticks-line-stays-there.kav), [an-unknown-template-escape-is-an-error](../../../conformance/01-basics/an-unknown-template-escape-is-an-error.kav), [json-over-lines-in-a-template](../../../conformance/01-basics/json-over-lines-in-a-template.kav).
