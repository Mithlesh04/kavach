# compiler/lexer (`kavach-lexer`)

Turns `.kav` source text into tokens: spec [chapter 1](../../docs/spec/01-basics/README.md). It never fails: it returns every token it could read plus a list of errors, so the compiler can report many problems in one run.

```rust
let lexed = kavach_lexer::lex("let total = 1 +\n    2");
// tokens: let total = 1 + 2 Eof   (the line break continues the statement)
```

## Files

| File | Job |
|---|---|
| `src/lib.rs` | Public API: `lex`, `Lexed`, `LexError` |
| `src/code.rs` | `Code`, the stable code each message of every stage is made with (spec 13.6, decision 0165) |
| `src/token.rs` | `Token`, `TokenKind`, `Keyword` (spec 1.6), punctuation table, line-continuation rule |
| `src/lexer.rs` | Main loop: spaces, comments, line breaks (spec 1.1), names, punctuation, brackets |
| `src/literals.rs` | Numbers, characters and escapes |
| `src/names.rs` | What a name may be: no keyword, no digit first (spec 1.5, 1.6) |
| `src/strings.rs` | Plain strings in quotes, and templates in backticks with `{…}` filled in (spec 1.7) |
| `src/comments.rs` | Comments (spec 1.2), and the two ways Python's habits meet them |
| `src/quotes.rs` | Text written with another language's quotes (spec 1.7, 13.6) |
| `src/tags.rs` | Which tagged templates have parameters: only a tag declared with `param` in the text reads `{…}` as code; under any other tag braces are text (spec 10.15). Reads the text twice when such a tag is used |
| `src/markup.rs` | Tags (spec 1.16): where a `<` starts one, by the token before; a tag's start, content and closing tag; tags left open closed after one error, so the rest of the file is read |
| `src/markup_text.rs` | A tag's text: its spaces as JSX leaves them, and its mistakes (a `//` line, a symbol that goes in a hole, an HTML entity) |
| `tests/tags.rs` | Tags' tokens, their spaces, their errors, and every file written before tags lexing as it did |
| `tests/tokens.rs` | Table-driven tests: source → expected tokens |
| `tests/spec_sync.rs` | Keywords match spec 1.6; every conformance test and example lexes as expected |
| `tests/random_input.rs` | 3,000 random inputs: no panics, valid spans, balanced strings |
| `tests/common/mod.rs` | Shared test helpers: tokens shown as short text, so tests read like the source |

## Design notes

- **Line breaks are tokens.** `Newline` ends a statement, except inside `( )` and `[ ]`, after an operator, or before a line starting with `.` (spec 1.1).
- **Strings are split** into `StrStart`, `Text`, `InterpStart` (templates only) … `InterpEnd`, `StrEnd`, so interpolated expressions are ordinary tokens for the parser.
- **Number text is kept** for `Float` tokens, because context decides whether `0.1` is a `Float` or an exact `Decimal` (spec 1.7).
- **`>>` is one token.** The parser splits it when it closes two generic types (`Map<K, List<V>>`).
- **No dependencies.** Unicode names use the standard library; see `is_mark_like` in `src/lexer.rs`.

## Check

```
cargo test -p kavach-lexer
cargo clippy --all-targets
cargo fmt --check
```
