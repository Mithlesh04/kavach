# Type rules

Where the type checker's rules for "a value fits here" are written down, and which function decides each. The [spec](../spec/README.md) is the source of truth for every rule; this page maps each rule to the one place in [`compiler/checker`](../../compiler/checker/README.md) that decides it.

It answers section 6 of the [checker review](checker-review.md): before this page, the relation was spread over six functions, and which rules applied depended on which one a file happened to call.

- **Table 1** is the "fits" relation: one row per pair of type forms.
- **Table 2** is the flow matrix: the ways a value moves, and which properties each checks.

## The entry point

Every place a value goes asks one function, `Checker::fits(actual, expected, flow)` in [`fits.rs`](../../compiler/checker/src/fits.rs):

- `actual` is the value's type, `expected` the type where it goes.
- `flow` says how the value comes there. `Flow::Value(e)` is a value written at that place: a named function or a lambda it makes is checked against a function type's `uses` limit once what it uses is known (spec 3.4). `Flow::Typed` is a value known only by its type, as a branch's.

`fits` goes through the rules of table 1 in order, and the first that applies decides. The rules for numbers in types, frozen values and function types live in their own files, and are reached only through `fits` (or `fits_ty`, the same relation for a part of the value `fits` was asked about).

`Infer::unify` is not this relation. It makes two types **the same**, binding unknown types as it goes, and is right where the checker works a type out: a pattern's shape, a literal's type, the arguments of a generic call. Where a value is given, `fits` is asked.

## Table 1: the "fits" relation

A value of type **A** fits where **B** is needed when the row for the first matching pair says so.

| # | A → B | Fits when | Spec | Decided by |
|---|---|---|---|---|
| 1 | `Never` → anything | Always: `return`, `fail`, `break` and `panic(…)` never give a value | 3.1, 5 | `Infer::unify` |
| 2 | `Error` → anything, anything → `Error` | Always: the type is unknown because of an error already reported, so one mistake gives one message | — | `Infer::unify` |
| 3 | anything → a type not known yet | Always: the unknown type becomes A | 2.10 | `Infer::unify` |
| 4 | number literal → number type | `1` becomes any number type; `0.1` only `Float`, `Float32` or `Decimal`; either becomes a `T: Number` (`0.1` a `T: Floating`) | 1.7, 2.9 | `infer::fits` |
| 5 | `[T]<max: n>` → `[T]` (a type with numbers → the same without) | Always | 2.9 | `coerce_sized` (`size_checks.rs`) |
| 6 | `[T]` → `[T]<max: n>` | Never: only through `try List<T, max: n>(…)`, or a literal checked while compiling | 2.9 | `coerce_sized`, `size_checks.rs` |
| 7 | `[T]<len: 3>` → `[T]<len: n>` | The same kind of number, and the same number | 2.9 | `coerce_sized` |
| 8 | `Frozen<T>` → `Frozen<T>` | The same `T`; sealed with the same key type, or neither sealed | 2.20 | `coerce_frozen` (`frozen.rs`) |
| 9 | `Frozen<T>` → `T` | Only as an argument of a function that only reads that parameter, or where a value is only read (a comparison) | 2.20 | `coerce_frozen`, `frozen_reads.rs` |
| 10 | `T` → `Frozen<T>` | Never: call `.freeze()` | 2.20 | `coerce_frozen` |
| 11 | type → interface | The type implements it (`type X: I` or `extend X: I`), and the type arguments it implements it with are the interface's | 2.8, 2.15 | `implements_interface`, `iface_args_fit` |
| 12 | number literal → interface | Its own type, `Int` or `Float`, implements it | 2.8, 2.15 | `fits_ty` |
| 13 | `T` → `I?`, `T?` → `I?` | `T` implements `I` | 2.7, 2.15 | `fits_ty` |
| 14 | `fn` → `fn` | Rows 15–17 | 3.4 | `fn_fits` (`fn_values.rs`) |
| 15 | parameters and result | As many parameters; each parameter and the result the same type | 3.4 | `fn_fits` |
| 16 | can fail → can't fail; can't fail → can fail | Never; always, with an error that fits (row 25) | 3.4, 5.2 | `fn_fits`, `error_fits` |
| 17 | `uses` limit | A has a limit inside B's; or A is a named function or lambda written here, and what it uses is inside B's limit (checked once capabilities are known). B with no limit takes any | 3.4, 8.1 | `fits_limit`, `limits_broken` |
| 18 | `T` → `T?` | Always; `none` → `T?` too. A number literal fills `T` | 2.7 | `fits_ty` |
| 19 | generic type → the same type | Each type argument the same | 2.9 | `Infer::unify` |
| 20 | `Pair` (no arguments) → `Pair<Int>`, and back | Fits any instance. Refused in a signature (`type_args.rs`); in a field's or variable's type it is an open question of 2.9 | 2.9 | `Infer::unify_args` |
| 21 | distinct type ↔ the type it holds | Never: `NetId(7)` makes one, `.value` reads it | 2.21 | `Infer::unify` (two types) |
| 22 | number type → another number type, `Int<bits: n>` or `Int<range: …>` ↔ `Int` | Never: there are no implicit number conversions; convert with `Int8(x)` | 2.1 | `Infer::unify` (two types) |
| 23 | anonymous record → anonymous record | The same field names, each field the same type. A record literal where one is expected checks each field with `fits`, so a `T` fills a `T?` field | 2.14 | `Infer::unify`, `exprs.rs` |
| 24 | list, set, dict, optional, tuple, range → the same form | Each part the same type | 2.2, 2.3, 2.7 | `Infer::unify` |
| 25 | error type → a function's error type | The same type, the `Error` catch-all, or a union with a variant of that name | 5.2 | `error_fits` (`failures.rs`) |
| 26 | `StrView`, `TextBuilder` → `String` | Where text is read: comparisons, `+`, text functions | 2.18 | `text_views.rs` (`is_text`) |
| 27 | number → `Tensor<T>` argument | A tensor of shape `[]` holding it | 14.33 | `number_as_tensor` (`std_tensor.rs`) |
| 28 | anything else | Never | — | `Infer::unify` |

## Table 2: the flow matrix (first draft)

The ways a value moves, and which property each checks. **fits** means `Checker::fits`, so every row of table 1, numbers in types and frozen values included. **open** is a gap, or a cell not reviewed yet.

| Flow | Type (table 1) | Function limit | Where |
|---|---|---|---|
| Argument of a function or method | fits | fits | `calls.rs` (`args_with`) |
| Field, when a record is made | fits | fits | `construct.rs` → `args_with` |
| Default of a parameter or a field | fits | fits | `items.rs` (`check_expect`) |
| `return`, and a body's last value | fits | fits | `failures.rs`, `items.rs` |
| `const x: T = v`, `let x: T = v` | fits | fits | `items.rs` |
| `x = v`, `x[i] = v`, `m[k] = v` | fits | fits | `items.rs` (`check_assigned`) |
| `x += v` and the other `op=` | fits | fits | `operators.rs`, `user_ops.rs` |
| `(a, b) = v` | fits | fits | `tuple_assign.rs` |
| List item | fits, as a typed value | open | `exprs.rs` |
| Dict key and value | fits against a new unknown type; the whole dict against the expected type | open | `exprs.rs` |
| Tuple item | the whole tuple against the expected type | open | `exprs.rs` |
| Anonymous record field | fits, when the record's type is expected | fits | `exprs.rs` |
| `if` and `match` branch, with an expected type | fits | fits | `patterns.rs` (`branch`) |
| `if` and `match` branches, joined | fits, as a typed value | open | `patterns.rs` |
| `??` right side | fits | fits | `operators.rs` |
| Condition | fits `Bool` | — | `items.rs` (`condition`) |
| Comparison operand | fits, as a read (a frozen value may be compared) | — | `frozen.rs` (`expect_read`) |
| Lambda result, with a type written on the lambda | `Infer::unify`: open | open | `lambdas.rs` |
| Key given to a program's own indexer | `Infer::unify`: open | open | `user_index.rs` (`key_fits`) |
| Error passed on by `try` | `error_fits` | — | `failures.rs` |
| Text interpolation `{x}` | any type | — | `exprs.rs` |
| Element of a type argument (`Box<fn…>`) | the whole value | open | — |

Three properties are not checked per flow, so they have no column:

- **Secrets** (spec 8.7) follow the value: anything made from a secret is secret, and a variable given one is secret in its whole function (`secrets.rs`, `secret_flow.rs`). They are checked where a value leaves: `print`, text, an argument to a parameter that is not `secret`, a result, an AI prompt.
- **Capabilities** (spec 8.1) are charged where a function is called or made into a value, and where a default or an invariant runs (`capabilities.rs`, `cap_parts.rs`).
- **Private and `pub(read)` fields** (spec 10.1) are checked where a record is made, a field changed, or a value decoded (`json.decode`, `cli.parse`, `ask`: `decode_access.rs`).

### `Infer::unify` sites that are not "fits"

Most of the direct `unify` calls work a type out, and are right as they are: a pattern's shape (`patterns.rs`, `destructure.rs`, `record_patterns.rs`), a literal's type when nothing else says (`tagged_templates.rs`, `where_bounds.rs`, `numbers.rs`, `gpu.rs`), the type arguments of a generic call or type (`instances.rs`, `size_calls.rs`, `table_methods.rs`), and trying each of several methods to choose one (`op_impls.rs`, `list_keys.rs`, `std_tensor.rs`). Two give a value where a type is written, and are open in table 2: a lambda's written result (`lambdas.rs`) and a key given to an indexer (`user_index.rs`).
