# compiler/resolver (`kavach-resolver`)

Links every name in a file to its declaration, and checks the rules that only need names (spec 1.4, 1.5, 3.1):

- unknown names, with a suggestion: "`totl` is not defined; did you mean `total`?"
- a local used before its `const`
- a name declared twice in one scope
- assigning to a `const`, a parameter or `self`
- naming styles: `snake_case` values, `PascalCase` types (with the corrected spelling)
- a warning for names that mix look-alike scripts (Latin `a` and Cyrillic `а`)

Field and method names (`order.total`) need types, so the type checker resolves those. A bare variant found in several unions (`Open` in `Door` and `Shop`) is recorded in `ambiguous` for the type checker to settle from context (spec 2.6).

## Files

| File | Job |
|---|---|
| `src/lib.rs` | Public API: `resolve`, `resolve_modules`, `resolve_program`, `Resolution`, `Def`, `DefKind`, `Diagnostic` |
| `src/modules.rs` | Modules (spec 10.1–10.2): a scope per file, `use` between modules, `pub` checks; the built-in types of `std.*` modules (`Json`) visible everywhere |
| `src/known_names.rs` | Names everyone knows from JavaScript and Python (`parseInt(s)`, `Math.round(x)`, `process.env`): what to write instead (spec 13.6) |
| `src/refusals.rs` | The variant `Denied` of a capability's error union, added where the union doesn't write it, and `CapabilityError` for a method with no error (spec 8.2) |
| `src/resolver.rs` | Scopes, definitions, lookups, error messages |
| `src/decls.rs` | Pass 1 collects top-level names (usable before they appear); pass 2 resolves each declaration |
| `src/std_names.rs` | The standard library's public types in every module, and `use std.time.{Date, utc}` |
| `src/walk.rs` | Statements, expressions |
| `src/patterns.rs` | Patterns: the names they bind, the variants they name |
| `src/types.rs` | Written types, through their module for `orders.Order` |
| `src/assignable.rs` | The assignment check: only `let` bindings change, with advice that fits a `const`, a parameter or a loop's name |
| `src/set_names.rs` | `x = 5` for an `x` that doesn't exist yet, as Python makes a variable (spec 1.4) |
| `src/floor_division.rs` | `7 // 2`, where the `//` starts a comment: a warning (spec 1.2) |
| `src/offered.rs` | `pub(out)` (spec 10.1): an error in an application, and only these names of another package may be used |
| `src/unused.rs` | Unused warnings (spec 1.4, 10.1): variables, and functions, types and module constants by their `pub` level |
| `src/unused_params.rs` | Parameters a function never reads (spec 1.4): a warning, except where something else fixes the signature (an interface or capability method, a function used as a value) |
| `src/plain_strings.rs` | A string in quotes that looks like it wanted a template, `"Hello, {name}"`, `"$name"`, `"\(name)"`: a warning to write it in backticks; `` `${name}` `` in a template warns that the `$` is written too (spec 1.7, decision 0131) |
| `src/tag_names.rs` | A tag's name (spec 1.16): the nearest function of that name, skipping variables and modules |
| `src/naming.rs` | `snake_case`, `PascalCase` and mixed-script checks; two fields with one JSON name (spec 2.12); the near name offered for a wrong one |
| `src/prelude.rs` | Built-in names: types, capabilities, prelude functions |
| `tests/names.rs` | What names refer to, and every error message |
| `tests/spec_sync.rs` | Every conformance test and example resolves as expected |

## Scopes

Prelude → module → function (generic parameters, parameters) → blocks. Special scopes: `result` in `ensure`; a record's fields in its `invariant`; the limited method's parameters plus `sum` and `count` in an agent's `limit` rules.
