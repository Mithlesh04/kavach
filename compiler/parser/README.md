# compiler/parser (`kavach-parser`)

Turns tokens into a syntax tree ([`kavach-ast`](../ast/README.md)). It never fails: it returns a tree for everything it could read plus every error, lexer errors included, so one run reports many problems.

```rust
let parsed = kavach_parser::parse("fn add(a: Int, b: Int) -> Int { a + b }");
assert!(parsed.errors.is_empty());
```

## Files

| File | Job |
|---|---|
| `src/lib.rs` | Public API: `parse`, `Parsed`, `SyntaxError` |
| `src/parser.rs` | Token cursor, error reporting, recovery |
| `src/items.rs` | Declarations: types, interfaces, `extend`, `use` |
| `src/agents.rs` | Agents (spec 8.3): `model`, `settings`, `can` with its block of rules, `limit`, `approve`, handlers |
| `src/capability.rs` | `capability` declarations (spec 8.2), and what methods with bodies can't have |
| `src/fns.rs` | Functions: signature clauses in their fixed order (spec 3.5), `deprecated` (12.6) |
| `src/type_decls.rs` | `type` declarations: unions and records with fields, invariants, methods |
| `src/json_names.rs` | A field's names in JSON: `kind: String as "type"`, `as "userId" \| "user_id"`, and `json camel` on a record (spec 2.12) |
| `src/loaded.rs` | The members of `extern c "name" { … }`, C functions, C variables (`const name: Ptr<T>`) and C unions (`union Name { … }`), and `extern c library Name { … }` (spec 10.7): the block made a type `Name` holding its functions' addresses, with `open` and one method per C function |
| `src/test_decls.rs` | `test` blocks (spec 11.8): `uses`, `with` and `approvals: [yes, no]` |
| `src/stmts.rs` | Blocks, `const`/`let`, assignment, `for`, `while`, `assert` |
| `src/places.rs` | What an assignment can set (spec 1.4, 1.14): a place or a tuple of places; Python's `a, b = b, a` gets a message showing how Kavach writes it |
| `src/exprs.rs` | Operator precedence (spec 1.8), `try`/`catch`/`fail`, calls, fields, `with` |
| `src/args.rs` | A call's arguments (spec 3.2) |
| `src/optional_calls.rs` | `base?.name(args)` (spec 2.7), written as an `if let` |
| `src/index.rs` | What is written inside `x[ … ]` (spec 2.19): an index, `#k` from the end, a slice `start:end:step`, or one part per dimension |
| `src/primary.rs` | Literals, strings, lambdas, lists, `if`, `match` |
| `src/tags.rs` | Tags (spec 1.16): the call a tag stands for, its attributes as named arguments, its content as a list of `Content` items |
| `src/maps.rs` | Dict literals with braces, `{"a": 1}`, `{name: x}`, `{[key]: x}`, `{:}`, told apart from blocks (decisions 0129, 0130) |
| `src/literals.rs` | Tagged literals (spec 10.15): the `literal` declaration, and a name written right before a string, `sql"…"` or `pg.sql"…"` |
| `src/patterns.rs` | Patterns (spec 4.3) |
| `src/types.rs` | Types and generic parameters |
| `src/other_loops.rs` | Loops as other languages write them (spec 4.4, 13.6) |
| `src/other_values.rs` | Values written with another language's word: `new User()`, `lambda x: x + 1` (spec 13.6) |
| `src/other_words.rs` | Words other languages start a line with: `function`, `enum`, `delete` (spec 13.6) |
| `tests/expressions.rs`, `tests/declarations.rs` | Source → expected tree, printed as S-expressions |
| `tests/syntax_errors.rs` | Error messages, lines, and recovery |
| `tests/spec_sync.rs` | Every conformance test and example parses as expected; 3,000 random inputs never crash it |
| `tests/spans.rs` | No two expressions of a program share the place their checked types are kept by |
| `tests/common/mod.rs` | Trees printed as short S-expressions, `(+ 1 (* 2 3))`, so a test compares a whole tree in one line |

## Design notes

- **Errors explain the fix**: "write the type of `x`: parameters always have a type", "`!` must come before `require`".
- **Recovery is line-based.** After an error the parser skips to the end of the line and carries on.
- **`<` after a name** starts type arguments only if they are followed by `(`: `ask<Decision>(…)` is a call, `a < b` a comparison.
- **Contextual keywords** (`fails`, `context`, the agent words `can`, `limit`, `approve`, `on`, `when`, `by`, `per`) are names to the lexer; the parser recognizes them only in their place (spec 1.6).
- **Variants start with a capital letter** (spec 1.5), so `Paid` in a pattern is a variant and `paid` a new binding.
