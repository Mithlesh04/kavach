# Type rules

Where the type checker's rules for "a value fits here" are written down, and which function decides each. The [spec](../spec/README.md) is the source of truth for every rule; this page maps each rule to the one place in [`compiler/checker`](../../compiler/checker/README.md) that decides it.

It answers section 6 of the [checker review](checker-review.md): before this page, the relation was spread over six functions, and which rules applied depended on which one a file happened to call.

- **Table 1** is the "fits" relation: one row per pair of type forms.
- **Table 2** is the flow matrix: the ways a value moves, and which properties each checks.

## The entry point

Every place a value goes asks one function, `Checker::fits(actual, expected, flow)` in [`fits.rs`](../../compiler/checker/src/fits.rs):

- `actual` is the value's type, `expected` the type where it goes.
- `flow` says how the value comes there. `Flow::Value(e)` is a value written at that place: a named function or a lambda it makes is checked against a function type's `uses` limit once what it uses is known (spec 3.4). `Flow::Typed` is a value known only by its type, as a branch's.

`fits` goes through the rules of table 1 in order, and the first that applies decides; rows 29–31, for inline unions, are asked right after numbers in types and frozen values. The rules for numbers in types, frozen values and function types live in their own files, and are reached only through `fits` (or `fits_ty`, the same relation for a part of the value `fits` was asked about).

`Infer::unify` is not this relation. It makes two types **the same**, binding unknown types as it goes, and is right where the checker works a type out: a pattern's shape, a literal's type, the arguments of a generic call. Where a value is given, `fits` is asked.

## Table 1: the "fits" relation

A value of type **A** fits where **B** is needed when the row for the first matching pair says so.

| # | A → B | Fits when | Spec | Decided by |
|---|---|---|---|---|
| 1 | `Never` → anything | Always: `return`, `fail`, `break` and `panic(…)` never give a value | 3.1, 5 | `Infer::unify` |
| 2 | `Error` → anything, anything → `Error` | Always: the type is unknown because of an error already reported, so one mistake gives one message | — | `Infer::unify` |
| 3 | anything → a type not known yet | Always: the unknown type becomes A | 2.10 | `Infer::unify` |
| 4 | number literal → number type | `1` becomes any number type but a float; `0.1` only `Float`, `Float32` or `Decimal`; either becomes a `T: Number` (`0.1` a `T: Floating`) | 1.7, 2.9 | `infer::fits` |
| 5 | `[T]<max: n>` → `[T]` (a type with numbers → the same without) | Always | 2.9 | `coerce_sized` (`size_checks.rs`) |
| 6 | `[T]` → `[T]<max: n>` | Never: only through `try List<T, max: n>(…)`, or a literal checked while compiling | 2.9 | `coerce_sized`, `size_checks.rs` |
| 7 | `[T]<len: 3>` → `[T]<len: n>` | The same kind of number, and the same number | 2.9 | `coerce_sized` |
| 7a | `Tensor<T, shape: [3, 4]>` → `Tensor<T, dims: 2>` | The shape has as many sizes; back, or from a plain `Tensor<T>`, only through `try Tensor<T, …>(t)` | 14.33 | `sizes_fit` (`tensor_types.rs`) |
| 8 | `Frozen<T>` → `Frozen<T>` | The same `T`; sealed with the same key type, or neither sealed | 2.20 | `coerce_frozen` (`frozen.rs`) |
| 9 | `Frozen<T>` → `T` | Only as an argument of a function that only reads that parameter, or where a value is only read (a comparison) | 2.20 | `coerce_frozen`, `frozen_reads.rs` |
| 10 | `T` → `Frozen<T>` | As a copy (a maintainer, 2026-12-06); a sealed `Frozen<T, K>` still needs `.freeze(key:)` | 2.20 | `coerce_frozen` |
| 11 | type → interface | The type implements it (`type X: I` or `extend X: I`), and the type arguments it implements it with are the interface's | 2.8, 2.15 | `implements_interface`, `iface_args_fit` |
| 12 | number literal → interface | Its own type, `Int` or `Float`, implements it | 2.8, 2.15 | `fits_ty` |
| 13 | `T` → `I?`, `T?` → `I?` | `T` implements `I` | 2.7, 2.15 | `fits_ty` |
| 14 | `fn` → `fn` | Rows 15–17 | 3.4 | `fn_fits` (`fn_values.rs`) |
| 15 | parameters and result | As many parameters; each parameter and the result the same type, but for the `uses` limits of functions in them (below) | 3.4 | `fn_fits`, `limits_fit` |
| 16 | can fail → can't fail; can't fail → can fail | Never; always, with an error that fits (row 25) | 3.4, 5.2 | `fn_fits`, `error_fits` |
| 17 | `uses` limit | B with no limit takes any. Otherwise A has a limit inside B's; or A is a named function or lambda written here, and what it uses is inside B's limit, checked once capabilities are known. A value known only by a type with no limit doesn't fit | 3.4, 8.1 | `fits_limit`, `limits_broken` |
| 18 | `T` → `T?` | Always; `none` → `T?` too. A number literal fills `T` | 2.7 | `fits_ty` |
| 19 | generic type → the same type | Each type argument the same, functions in them with the same `uses` limits (below) | 2.9 | `same`, `limits_fit` |
| 20 | `Pair` (no arguments) → `Pair<Int>`, and back | Fits any instance. Refused in a signature (`type_args.rs`); in a field's or variable's type it is an open question of 2.9 | 2.9 | `Infer::unify_args` |
| 21 | distinct type ↔ the type it holds | Never: `NetId(7)` makes one, `.value` reads it | 2.21 | `Infer::unify` (two types) |
| 22 | number type → another number type, `Int<bits: n>` ↔ `Int`, `Int` → `Int<range: …>` | Never (but rows 35 and 36): there are no implicit number conversions; convert with `Int8(x)` | 2.1 | `Infer::unify` (two types) |
| 23 | anonymous record → anonymous record | The same field names, each field the same type. A record literal where one is expected checks each field with `fits`, so a `T` fills a `T?` field | 2.14 | `same`, `collection_literals.rs` |
| 24 | list, set, dict, optional, tuple, range → the same form | Each part the same type, but for the `uses` limits of functions in them (below). A literal where its type is expected checks each part with `fits`, so a `T` fills a `T?` part | 2.2, 2.3, 2.7 | `same`, `limits_fit`, `collection_literals.rs` |
| 24a | `[T]`, `Range<T>`, `Receiver<T>` → `Stream<T>` | The items are the same type; read item by item, with no copy. `Stream<T>` → `[T]` never: `.to_list()` keeps its items | 2.22 | `source_item` (`streams.rs`) |
| 25 | error type → a function's error type | The same type, the `Error` catch-all, or an inline union the type is a member of | 5.2 | `error_fits` (`failures.rs`), `error_joins` (`inline_unions.rs`) |
| 26 | `StrView`, `TextBuilder` → `String` | Where text is read: comparisons, `+`, text functions | 2.18 | `text_views.rs` (`is_text`) |
| 27 | number → `Tensor<T>` argument | A tensor of shape `[]` holding it | 14.33 | `number_as_tensor` (`std_tensor.rs`) |
| 28 | anything else | Never | — | `Infer::unify` |
| 29 | inline union → inline union | Every member of A is a member of B: `String \| Int` fits `String \| Int \| Bool`. The value keeps its tag | 2.6 | `fits_union` (`inline_unions.rs`) |
| 30 | member's type → inline union | The same type as a member, else the one member it fits (a number literal takes its own type first); more than one is a compile error that asks for a type. Only a value written here (`Flow::Value`) can be made a member: the checker notes where, for running code (`UnionFacts::wraps`) | 2.6 | `fits_union`, `member_for` |
| 31 | `T?` → inline union with `none` | `T` is a member, or an inline union with no other members | 2.6, 2.7 | `fits_ty`, `fits_union` |
| 32 | list, range, receiver → `Stream<T>` | Its items are `T`; a range that never ends doesn't (1.8, `endless.rs`). A `Stream<T>` where a list is expected never fits: the message says to write `.to_list()`. A stream is read once (`streams_once.rs`). A method on a stream that a call opens and can fail with `E` gives a result that fails with `E` (`stream_base`, `opened_error`) | 2.22 | `fits_ty`, `source_item` (`streams.rs`) |
| 33 | record → a shape made from it (`User only id`) | Never: the help line names `u.only(…)` or `u.without(…)`. The shape is an anonymous record (row 23); what it was made from is ignored by equality, but for its `secret` fields (0292) and its JSON names (0290) | 2.24 | `whole_record` (`made_types.rs`) |
| 34 | string literal → `Char`, `Char?` | It is written out and holds exactly one character; it is then the `Char`. A value of type `String` never fits | 2.1 | `char_text` (`char_texts.rs`) |
| 35 | whole number written alone → `Float`, `Float32`, or an optional of one | The place itself is one, as a declaration or the receiver says it, the number is beside one in an operator, or it is given to one of `std.math`'s functions of floats; and the float holds it exactly. Beside a written fraction it may be a `Decimal` too, where the place makes them one. Never through a type variable. A whole number in generic code is checked the same way for each type the code is called with (`written_generic.rs`) | 2.1, 2.9 | `whole_given`, `whole_as_float` (`written_whole.rs`) |
| 36 | `Int<range: …>` → `Int`, `Int?` | The place itself is an `Int` or an `Int?`, as a declaration or the receiver says it; never in an operator, nor through a type variable. Noted by span, for the interpreter (`Settled::widened`) | 2.1 | `range_given` (`range_values.rs`) |
| 37 | a value given to an `inout` parameter | It fits by the rows above, and any value of the parameter's type fits it back: a `String<max: 4>` fits a `String`, but not an `inout` one | 3.9 | `check_comes_back` (`inout_types.rs`) |
| 38 | `Shared<A>` → `Shared<B>`, `Weak`, `Sender`, or a generic type that holds one | `A` fits `B` by the rows above, and any `B` fits `A` back, as every copy sees one value: a `Shared<String<max: 4>>` is no `Shared<String>` | 6.2 | `shared_fits` (`inout_types.rs`) |

### Function limits inside other types

A function type's `uses` limit (spec 3.4) holds wherever the function type is written, not only at the top: in a list's items, a dict's values, a tuple's parts, an optional, a field's type and a type argument. Two types that are the same apart from the limits of functions in them fit as the way values go between them allows (`Way` in `fits.rs`):

| Where the function is | Fits when | Why |
|---|---|---|
| Read out of the value: a list's item, a dict's value, a tuple's part, a function's result | A's limit is inside B's (B may allow more) | Values are copied (spec 6.1), so code that reads B's functions can only get ones that keep to B's limit |
| A function's parameter | B's limit is inside A's (the other way) | The function will be given what B's callers pass |
| A type argument, as `Box<fn() -> Int uses Random>` | The limits are the same | A type argument may be held in a `Shared<T>`, which every copy changes, so neither way is safe |

Making a generic record or variant where its type is expected takes the expected type's arguments that hold a limited function type, so `Box(item: f)` where a `Box<fn() -> Int uses Random>` is expected checks `f` against the limit (`construct.rs`). When two branches give a function with a limit and one without, the branches give the one without (`wider_fn`).

### Values that meet

A list literal's items, a dict literal's values and the branches of an `if` or `match` need one type when none is written ([decision 0278](../decisions/0278-values-that-meet-in-one-place.md)). Each value is asked to fit the type the ones before it gave (`common_type.rs` for literals, `branches` in `patterns.rs`), and two rules widen that type first: a `none` makes it optional (spec 2.7), and a collection's own number that the values don't share is dropped (`common_numbers`, spec 2.9).

## Table 2: the flow matrix

The ways a value moves, and which property each checks. **fits** means `Checker::fits`, so every row of table 1, numbers in types and frozen values included. **—** means the property doesn't apply there.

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
| List item | fits | fits | `collection_literals.rs` |
| Dict key and value | fits, when the dict's type is expected | fits | `collection_literals.rs` |
| Tuple part | fits, when the tuple's type is expected | fits | `collection_literals.rs` |
| Anonymous record field | fits, when the record's type is expected | fits | `collection_literals.rs` |
| `if` and `match` branch, with an expected type | fits | fits | `patterns.rs` (`branch`) |
| `if` and `match` branches, joined | fits, as a typed value; functions join to the wider limit | fits | `patterns.rs` |
| `??` right side | fits | fits | `operators.rs` |
| Condition | fits `Bool` | — | `items.rs` (`condition`) |
| Comparison operand | fits, as a read (a frozen value may be compared) | — | `frozen.rs` (`expect_read`) |
| Lambda's last value, after a `return` in it | fits, as a typed value: a `T` fills a `return none`'s `T?` | fits | `lambdas.rs` |
| Key given to a program's own indexer | fits, as a typed value | fits | `user_index.rs` (`key_fits`) |
| Error passed on by `try` | `error_fits` | — | `failures.rs` |
| Text interpolation `{x}` | any type | — | `exprs.rs` |
| Field of a generic record made where its type is expected | fits, against the expected type argument when it holds a limited function | fits | `construct.rs` |

Three properties are not checked per flow, so they have no column:

- **Secrets** (spec 8.7) follow the value: anything made from a secret is secret, and a variable given one is secret in its whole function (`secrets.rs`, `secret_flow.rs`). They are checked where a value leaves: `print`, text, an argument to a parameter that is not `secret`, a result, an error, an AI prompt. Whether a field is `secret` is part of an anonymous record's type (`Made`, `secret_types.rs`), a method called on a secret is checked with a secret `self` (`secret_methods.rs`), and errors made from secrets are in `secret_errors.rs`.
- **Capabilities** (spec 8.1) are charged where a function is called or made into a value, and where a default or an invariant runs (`capabilities.rs`, `cap_parts.rs`).
- **Private and `pub(read)` fields** (spec 10.1) are checked where a record is made, a field changed, or a value decoded (`json.decode`, `cli.parse`, `ask`: `decode_access.rs`).

### `Infer::unify` sites that are not "fits"

The direct `unify` calls work a type out, and are right as they are: a pattern's shape (`patterns.rs`, `destructure.rs`, `record_patterns.rs`), a literal's type when nothing else says (`tagged_templates.rs`, `where_bounds.rs`, `numbers.rs`, `gpu.rs`), the type arguments of a generic call or type (`instances.rs`, `size_calls.rs`, `table_methods.rs`), and trying each of several methods to choose one (`op_impls.rs`, `list_keys.rs`, `std_tensor.rs`).
