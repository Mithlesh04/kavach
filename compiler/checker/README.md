# compiler/checker (`kavach-checker`)

Checks types and the rules that need them (spec chapters 2–7), on one parsed and resolved file. Every message says how to fix the problem:

| Rule | Example message |
|---|---|
| Types match; no implicit number conversions (2.1) | expected a `Float`, and `n` is an `Int`: a value keeps its number type … Convert it where that is meant: `Float(n)` |
| No null (2.7) | `Int` can't hold `none`: write `Int?` for a value that may be missing |
| Records use named arguments and every field (2.4) | missing field `email` for `User` |
| Interfaces are explicit (2.8) | `User` does not implement `Describe`: write `type User: Describe` or `extend User: Describe` |
| Ambiguous variants need their union (2.6) | `Open` is a variant of several types: write `Door.Open` or `Shop.Open` |
| Secrets stay secret (2.11) | `card_number` is secret, so it can't go into `print` |
| Functions without `->` return nothing (3.1) | `double` has no `->`, so it returns nothing, but its last line is a value: write `-> Int` |
| Results are used (3.7) | the result of `add` is unused: use it, or write `const _ = …` to throw it away |
| Conditions are `Bool` (4.1) | conditions must be `Bool`, not `Int`: there is no truthiness |
| `match` covers every case (4.3) | this `match` does not cover `Refunded` |
| Errors are handled (5) | `check_age` can fail: handle the error with `try`, `catch` or `match` |
| `try` fits the caller's errors (5.2) | `try` passes the error on, but `double_age` has no `!` in its signature |
| Arena values don't escape (6.3) | this value was made inside the `arena` and can't be stored outside it |
| `unsafe` needs opt-in (6.4) | this package doesn't allow `unsafe`: set `unsafe = true` in kavach.toml |
| Contracts are pure (7.5) | a contract can't call `noisy_check`: it uses Console |

Capabilities, agents and `ask` (spec chapter 8) and GPU code (chapter 15) are checked too.

## How it works

Hindley–Milner-style inference with unification. A number literal starts as an unknown type that may only become a number (`0.1` only a `Float` or `Decimal`), so context decides its type (spec 1.7), up to the end of the statement it is in (`src/own_numbers.rs`). A whole number is taken as a float only by its place (`src/written_whole.rs`), never through an unknown type. A call to a function with `! E` has type `Result(T, E)`, which only `try`, `catch`, `match` and `example` accept. Anywhere else, it is reported as an unhandled error.

## Files

| File | Job |
|---|---|
| `src/lib.rs` | Public API: `check`, `Options` |
| `src/checked.rs` | `Checked`: what checking found, for the stages after it |
| `src/ty.rs`, `src/infer.rs` | Types; type variables, unification, substitution |
| `src/checker.rs` | State, type display, mismatch messages |
| `src/decl_info.rs` | What the checker keeps about each declaration: fields, parameters, signatures, variants, types |
| `src/show.rs` | Types shown in messages as people write them, with their unknown parts settled |
| `src/fits.rs` | Whether a value fits where it goes: the one relation every place a value goes asks (table 1 of [type-rules.md](../../docs/architecture/type-rules.md)) |
| `src/common_type.rs` | The one type a list literal's items or a dict literal's values have together when none is written (spec 2.7, 2.9, decision 0278) |
| `src/mixed_literals.rs` | The help line that writes the type of a list or dict literal with values of different types (spec 2.6) |
| `src/markup.rs` | A tag's content (spec 1.16): what each hole gives by its type, text joined into one item and made with `FromText`, and what `children` may be (`ContentPlan`) |
| `src/mismatch.rs` | "expected `X`, found `Y`" messages and how a value is described in them |
| `src/number_advice.rs` | The line such a message says to write: conversions go on the numbers that are divided, never around the division (decision 0268) |
| `src/number_later.rs` | What such a message can say only once the file is checked: a `Decimal` in the same expression, or a division inside the function called (decision 0268) |
| `src/number_mismatch.rs` | Two number types that don't mix: which is which, why, and the line to write; a `let` or `const` whose number type is missing (spec 1.7, 2.1, decision 0268) |
| `src/text_views.rs` | `StrView` methods, a `StrView` given to a `TextBuilder` (whose methods are in the catalog), `s.view()`, and text compared with views (spec 2.18) |
| `src/module_consts.rs` | Module constants (spec 1.13), checked before the functions that read them |
| `src/const_state.rs` | State a module constant's type hides (spec 1.13): a function or a value behind an interface that keeps a `Shared` |
| `src/reflect.rs` | `T.members()`, `m.members()` and `x.has_member(name)` (spec 14.32), worked out while compiling |
| `src/collect.rs` | Signatures of functions, types and methods |
| `src/columns.rs` | `Columns` records: only plain fields, on the declaration, not with `Drop` (spec 2.26) |
| `src/written.rs` | Written types → checker types |
| `src/instances.rs` | A generic type's instances: fresh type arguments for each use, or the ones written at a construction (spec 2.9) |
| `src/distinct.rs` | Distinct types (spec 2.21): `type NetId = distinct Int`, a record of one field, `value`, never mixed with another type |
| `src/enums.rs` | Enums (spec 2.6): `name()`, `Type.all()` and `Type.parse(text)`, and `value()` and `Type.from(value)` for variants with values |
| `src/inline_unions.rs` | Inline unions (spec 2.6): their members, one order per set, which member a value is where it fits, and the facts running code needs (`UnionFacts`) |
| `src/is_checks.rs` | `s: String` arms and `x is T` (spec 2.6, 2.15), and the narrowing `is` gives an `if` and `and` |
| `src/type_of.rs` | `reflect.type_of(x)` (spec 14.32): a type's kind and name, or the types a value may hold; a `Type` compared with a type's name |
| `src/sizes.rs` | Numbers in types (spec 2.9): number parameters, number arguments, `[T]<max: n>` and the other built-in types with numbers |
| `src/explicit_generics.rs` | The generic arguments written in a call: types in order, numbers by name (spec 2.9) |
| `src/size_checks.rs` | What is checked about numbers in types: literals that don't fit, values given for other numbers, indexes past a `len`, changing a fixed-length list |
| `src/size_calls.rs` | `try List<Int, max: 2>(xs)` and the other conversions, `Ring<T, max: n>(…)`, and the numbers code generation needs (`Settled`) |
| `src/int_numbers.rs` | Whole numbers with numbers in their types (spec 2.1, 2.9, decision 0137): `Int<bits: 24>`, `UInt<bits: 12>`, `Int<range: 1..=65535>` |
| `src/own_numbers.rs` | A written number takes a type from its own statement: what is open at its end is an `Int` or a `Float` (spec 1.7, decision 0268) |
| `src/range_values.rs` | A range's value given where an `Int` is expected (spec 2.1, decision 0269) |
| `src/decimal_places.rs` | `Decimal<digits: 10, places: 2>` (spec 2.1, decision 0137): the type, the conversion `Decimal<…>(x)`, and literals that must fit it as written |
| `src/written_numbers.rs` | Written numbers whose type is worked out from what is around them (spec 1.7, 2.1): noted while checking, and checked against their type once every type is known, with the operators that type must have |
| `src/written_division.rs` | `18 / 100` beside a `Decimal` and in generic code: an error, as it could mean 0 or 0.18 (spec 1.8, decision 0268) |
| `src/written_places.rs` | A constant worked out from literals in a `Decimal<digits: …, places: …>` (spec 2.1): an error when it needs more places than the type has |
| `src/written_generic.rs` | Written numbers and `**` in generic code (spec 2.9), checked for each type the code is called with |
| `src/constants.rs` | Whole-number constants worked out exactly (spec 2.1, decision 0041): one that doesn't fit `Int` is a `BigInt` when no type is written |
| `src/where_bounds.rs` | `where T: Floating` on a method (spec 2.9): a bound the method adds to its type's parameter |
| `src/drops.rs` | `Drop` (spec 6.1): which types implement it, which values hold one, and that making one needs what its `drop` uses |
| `src/drop_holders.rs` | Which values may hold a `Drop` value, through fields, interfaces, functions and errors: an `inout` argument that can't is lent to its call |
| `src/items.rs` | Declarations, function bodies, blocks, statements, unused values |
| `src/exprs.rs` | Expressions: names, operators, lambdas |
| `src/names.rs` | The type of a name used as a value: a local, a function, a type through which a variant is reached, a field inside an `invariant` |
| `src/operators.rs` | Rules of single operators beyond "both sides the same number type" (spec 1.8): `**`, compound assignment, and no `==` on functions or values that hold one |
| `src/lambdas.rs` | Lambdas (spec 3.3): their parameter types from where they are used, and those settled after the rest of the function |
| `src/conversions.rs` | `T(value)` between built-in types (spec 2.1); a literal is read now, so `Int("abc")` is a compile error |
| `src/destructure.rs` | Destructuring in `const` and `let` (spec 1.12, decision 0037): lists, maps, records, nested patterns, and parts that may be missing |
| `src/dict_patterns.rs` | Dict patterns written with braces, `{host: h}`: a record pattern on a dict, made the dict pattern it means (spec 1.12) |
| `src/tuple_assign.rs` | Tuple assignment, `(a, b) = (b, a)` (spec 1.14): each place checked as `=` checks it alone |
| `src/collection_literals.rs` | List, dict, tuple and anonymous record literals: each part checked with `fits` where the literal's type is expected (spec 2.2, 2.3, 2.14) |
| `src/errors_present.rs` | An error is always a value (spec 5.1): no error type is optional, and `fail` takes no value that may be `none`, also through a type parameter |
| `src/failures.rs` | `try`, `fail`, `return`, error compatibility, `unsafe` |
| `src/calls.rs` | Calls and static calls |
| `src/call_args.rs` | A call's arguments matched to its parameters (spec 3.2): in order, by name, each checked against its type |
| `src/fn_values.rs` | Function values that can fail (spec 3.4, 5.2, decision 0085): a function's errors are part of its type |
| `src/infinity.rs` | `infinity` (spec 1.7): a `Float`, a `Float32` where one is expected, and never a whole number |
| `src/inout.rs` | `inout` arguments (spec 3.9, decision 0038): a place the caller could assign to, named nowhere else in the call |
| `src/inout_types.rs` | What comes back from an `inout` parameter must fit the variable given (spec 3.9) |
| `src/spawn_parts.rs` | The parts of a spawned call worked out before its task starts (spec 9.1), which the interpreter and lowering both read |
| `src/growing_calls.rs` | Generic calls whose types grow (spec 2.9): a call that gives `[T]` for `T` and comes back to its caller is refused, as its copies would never end |
| `src/iface_bounds.rs` | Interface bounds (spec 2.9) at a call, where a generic type is made, and where it is written with its arguments: met by a type that implements the interface, or by a type parameter bounded by it; a type not known yet is checked once it is |
| `src/type_args.rs` | Type arguments that must be known (spec 2.9): written in a signature (`Pair<Int>`, not `Pair`), and worked out or written at each call of a generic function |
| `src/construct.rs` | Making records and variants: named arguments, type arguments, number bounds (spec 2.4) |
| `src/context.rs` | What the code being checked is inside: its name, result and errors, and its `self`, refused in a function that takes none (spec 2.5) |
| `src/changes.rs` | What changes a value in place: `items.push(x)` needs `items` to be a `let` (spec 2.2), so never a part of `self` (2.5) or a value nothing keeps |
| `src/numbers.rs` | Number bounds: `T: Number` and `T: Floating`, `T(x)`, literals of type `T`, and the check that each call and value gives a number type (spec 2.9) |
| `src/written_whole.rs` | A whole number written alone taken as a float where one goes, and the check that the float holds it exactly (spec 2.1, decision 0268) |
| `src/methods.rs` | Method calls: a type's own, built-ins, `.timeout(d)`, and fields holding functions (spec 3.4) |
| `src/lost_changes.rs`, `lost_changes/` | A copy taken out of a list, dict or field, changed and never read again (spec 6.1): a warning; `written.rs` writes code for messages |
| `src/what_to_write.rs` | What to write instead, at the end of a message, with the program's own names (spec 13.6): `String(c)` for a `Char` given as text, `sort_by` for a comparing function |
| `src/extra_dots.rs` | A `?.` on a value that is never missing (spec 2.7): one error for a chain, with the chain to write |
| `src/no_method.rs` | The error for a method a type doesn't have: its code and what to write instead (spec 13.6) |
| `src/collection_ext.rs` | Methods added to lists, dicts, sets and rings with `extend<T> [T]` (spec 2.5) |
| `src/extend_names.rs` | What an `extend` may add (spec 2.5): no name the type has already, and a method only where its module is used |
| `src/table_methods.rs` | Grouping and statistics (spec 14.2): the result type of `mean` and `median`, other tools' names, and the removed `math.mean` and `collections.unique` and `counts` |
| `src/c_functions.rs` | C functions (spec 10.7): the types their signatures may use, and the Kavach functions C calls back |
| `src/fields.rs` | Fields, indexing, `with`, and arena escapes |
| `src/arena_escape.rs` | What may leave an `arena` (spec 6.3): only its block's value |
| `src/slicing.rs` | Indexing and slicing (spec 2.19): `x[#k]`, `x[start:end:step]`, `x[i, j]`, and the forms that are errors (`xs[-1]`) |
| `src/user_index.rs` | `Index`, `IndexSet` and `Slice` for a program's own types (spec 2.16, decision 0134) |
| `src/list_edits.rs` | What a list's `remove` and `remove_many` are given: positions, a range of them, and what to write instead of another language's `splice` (spec 2.2) |
| `src/list_keys.rs` | Indexing a program's own type with a key of any length, `t[1, #1]`, or with more than one `Index` (spec 2.16, decision 0136) |
| `src/pointers.rs` | C's pointer syntax on `Ptr<T>` (spec 6.4): `*p`, `p[i]` and `p + n`, only inside `unsafe`; and the check that raw memory is used only there |
| `src/patterns.rs` | Patterns: the names they bind, and their types (spec 4.3) |
| `src/branch_values.rs` | What the branches of an `if`, `if let` or `match` whose value is used give together: an `if` needs its `else`, and each branch ends with its value or leaves (spec 4.1), `none` in one branch makes the value optional (2.7) |
| `src/branches.rs` | `if`, `if let`, `match` and blocks (spec 4.1, 4.3): their branches, whose values agree on one type when the value is used |
| `src/coverage.rs` | Whether a `match`'s arms cover every case between them: each mix of the parts of a tuple, a record or a variant, and an optional's `none` (spec 4.3) |
| `src/missed.rs` | A case a `match` misses, named as its arm would be written (spec 4.3) |
| `src/record_patterns.rs` | Record patterns, `Customer(name, age)`: their fields' types and who may name them, and fields taken by name or by place, not both (spec 4.3) |
| `src/read_only.rs` | `pub(read)` fields (spec 10.1): changing one outside its type's module is refused |
| `src/frozen.rs` | Frozen values (spec 2.20): `x.freeze()`, `f.unfreeze()`, the changes refused, and where a `Frozen<T>` fits a `T` |
| `src/frozen_fn_args.rs` | A function given a frozen value's items where its parameter is written as a plain type must only read it (spec 2.20) |
| `src/frozen_parts.rs` | The parts of a value frozen all the way down stay frozen: fields, items, slices, `for` items and pattern names (spec 2.20) |
| `src/frozen_reads.rs` | Which functions only read a parameter, so a frozen value may be passed to it (spec 2.20); `frozen_reads/uses.rs`, the uses of the parameter and of its parts that can change in place |
| `src/frozen_sealed.rs` | Where a sealed value, the record `Sealed<T, K>` while running, is read as its value (spec 2.20) |
| `src/lost_tasks.rs` | Warnings for tasks cancelled before they do their work (spec 9.2): one a lambda spawns and gives back, and one nobody waits for that stops at its first wait |
| `src/loop_place.rs` | `on cores` and `on threads` loops (spec 4.9): each round writes only its own slot or adds whole numbers, and does no I/O on cores |
| `src/builtins.rs` | Prelude functions |
| `src/builtin_methods.rs` | Methods of built-in types the catalog doesn't have, and `x.timeout(d)` |
| `src/catalog.rs` | Methods of built-in types from the built-in catalog (`kavach_kir::catalog`, decision 0168), their signatures made into types for one receiver, and `changes_in_place`, whether a method changes its receiver |
| `src/stdlib.rs` | The standard library: `Set`, `use std.<module>` and its functions (spec 14) |
| `src/std_caps.rs` | The capability each call into the standard library needs (spec 8.1) |
| `src/std_matrix.rs` | The signatures of `matrix.product_id<T>`, behind `std.tensor`'s `@` (spec 14.33), and of `matrix.gpu_id<T>` and `matrix.checked_id<T>`, behind tensors on the GPU (spec 15.10); only the standard library may use them |
| `src/std_table.rs` | `std.table`'s rules that need types (spec 14.34): a row type's fields are cells, and `t["name"]` is typed by its field |
| `src/std_tensor.rs` | What the checker knows of `std.tensor` (spec 14.33): items are numbers or `Bool`s, `Tensor<U>(t)`, and numbers given where a tensor is asked for |
| `src/tensor_types.rs` | `Tensor<T, dims: 2>` and `Tensor<T, shape: [3, 4]>` (spec 14.33): written, shown, where one fits another, and `try Tensor<T, dims: 2>(t)` |
| `src/tensor_broadcast.rs` | Two tensors brought to one shape: known shapes must be the same, and what `broadcast_to` can't fill (spec 14.33) |
| `src/tensor_shapes.rs` | The shapes `std.tensor`'s own operations give, known while compiling, and the errors for sizes that never fit (spec 14.33) |
| `src/char_texts.rs` | Text of one character written where a `Char` is expected is that `Char` (spec 2.1): noted while checking, and put in its place in the program |
| `src/joined_chains.rs` | Each step of a chain over a list or range (`map`, `filter`, …, `sum`, `any`, …): loud or quiet, and whether it can fail or panic (spec 6.1), the one answer both engines join chains by |
| `src/grouped_sums.rs` | Whether a call is `xs.group_by(key).map_values(g => g.sum(f))`, a sum per key run in one pass (spec 14.2), so the interpreter and lowering decide alike, and which calls of grouping and tables may run on the GPU (spec 15.5) |
| `src/more_methods.rs` | More methods of built-in types the catalog doesn't have: `Bytes`' typed reads, lists' with type conditions, numbers', regular expressions' (spec 14.2) |
| `src/order.rs` | Which values have an order (spec 1.8), and the waits refused inside `Shared.update` (spec 6.2) |
| `src/method_names.rs` | The name of every built-in method, the catalog's and those typed by hand, for `builtin_methods` (code completion); a test keeps it in step with the hand-written tables |
| `src/processes.rs` | `spawn process` (spec 9.8): a call of a named, non-generic function whose arguments, result and error JSON can carry |
| `src/json.rs` | `Json` (spec 2.12): literals that become one where it is expected, and which types can be encoded |
| `src/json_texts.rs` | `json.decode_texts<T>` (spec 2.12): a record read from one text for each field, as a CSV row has them; `json.encode_texts` is in the built-in catalog |
| `src/generic_json.rs` | `json.decode<T>` of a type parameter, checked where `T` becomes a real type, at the generic call (spec 2.12) |
| `src/decode_access.rs` | `json.decode<T>`, `json.decode_texts<T>`, `cli.parse<T>` and `ask<T>` can't make another module's private or `pub(read)` fields (spec 2.12, 10.1) |
| `src/capabilities.rs` | Built-in capabilities: inferring and checking `uses` (spec 8.1) |
| `src/cap_parts.rs` | Capabilities outside a function's own body (spec 8.1, 2.8, 7.5): an interface method's `uses` (decision 0147), each package's defaults (0148), a field's default |
| `src/cap_bodies.rs` | What the bodies of a capability's own methods use (spec 8.2), apart from what a call of the method needs |
| `src/permissions.rs` | What an agent's `can`, `limit` and `approve` name (spec 8.3): a capability or a method it has |
| `src/agents.rs` | Agents and declared capabilities (spec 8.2, 8.3, 8.8): what `start` takes, the `Denied` variant every capability method's error needs, and `limit` and `approve` rules |
| `src/agent_settings.rs` | Each agent's `settings` (spec 8.5, decision 0060), worked out when the program is built |
| `src/ai_models.rs` | The `Model` of each agent and of each `ask` that names one (spec 8.4, decision 0056), worked out when the program is built |
| `src/ask_calls.rs` | `ask<T>`, `ai.ask_full<T>` and `ai.count` (spec 8.4): the prompt, the call's own `model:`, and the answer's type |
| `src/secret_errors.rs` | Errors made from a secret (spec 8.7): what `catch` names one, and `try`, `spawn` and `fail` refused |
| `src/secret_flow.rs` | Which variables hold a secret (spec 8.7), settled once the whole file is checked |
| `src/secret_methods.rs` | Methods called on a secret (spec 8.7): `self` is the secret inside them, refused at the call when they let it go |
| `src/secret_panics.rs` | Where a panic is about a secret (spec 8.7), so the running program writes `<secret>` for its values |
| `src/secret_types.rs` | A `secret` field as a part of an anonymous record's type (decision 0292): the message when a value and a type differ in one |
| `src/gpu.rs` | `gpu fn` (spec 15.1): its signature, its number literals, no recursion, and which `map`s may run on the GPU |
| `src/gpu_draw.rs` | `gpu vertex fn` and `gpu fragment fn`, `gpu.pipeline` typed `Pipeline<V, I, S, T>` with `depth:`, textures in fragment fns, and `frame.draw`'s arguments (spec 15.3) |
| `src/gpu_choice.rs` | Choosing a GPU (spec 15.6): the `GpuDevice` given to `gpu.on` and `on:`, and the `map`s of a `gpu(n) fn`, each needing `uses Gpu` |
| `src/user_ops.rs` | Operators for a program's own types through `Add`, `Sub`, `Mul`, `Div`, `Rem`, `Pow`, `Neg`, `MatMul`, `Comparable`, `Compare`, `BitAnd`, `BitOr`, `BitNot`, `BitXor`, `Shl` and `Shr` (spec 2.16) |
| `src/op_bounds.rs` | Operator bounds (spec 2.16, 2.9, decision 0115): `T: Add` lets generic code write `a + b` |
| `src/op_impls.rs` | An operator or indexing interface implemented more than once (spec 2.16, decision 0136): which method each use chooses |
| `src/conform.rs` | A type that says it implements an interface has each of its methods, with the same parameters, `inout`s, errors and types (spec 2.8) |
| `src/gpu_walk.rs` | The walk over a `gpu fn`'s body: what it may use, with a message naming anything else |
| `src/gpu_wide.rs` | A kernel's 64-bit atomics (spec 15.8): `inout` lists of `Int`s or `UInt64`s only atomics change, and the 64-bit values a kernel may make for them |
| `src/gpu_subgroup.rs` | A kernel's subgroup calls (spec 15.8): `gpu.subgroup_add(x)` and its kin, only in a `gpu kernel fn`'s own body, on `Int32`s, `UInt32`s or `Bool`s |
| `src/always_panics.rs` | Arithmetic that always panics (spec 1.8): division by a known `0`, `+ - *` of known values that can't fit, an index past a known list's end; `1 / 2` warns |
| `src/always_panics/help.rs` | The help line of an overflow of a type smaller than `Int` (spec 1.8): widen first, or wrap |
| `src/always_panics/lets.rs` | A `let` whose value is known where it is read (spec 1.8) |
| `src/always_panics/walk.rs` | The walk that finds them: what is known at each place, and nothing of what a test asks about in the code it decides about (spec 7.7) |
| `src/always_panics/lists.rs` | Lists whose length is known: an index or a position outside one, an item added to a full one (spec 1.8, 2.2) |
| `src/always_panics/lost_fractions.rs` | Warnings about a fraction a division loses before it is used: `Float(a / b)`, and `net * (vat / 100)` in a `Decimal` with places (spec 1.8) |
| `src/always_panics/dicts.rs` | Dicts whose keys are known: `.unwrap()` on a key one doesn't have (spec 1.8) |
| `src/always_panics/texts.rs` | Known text: too long for its `String<max: n>`, or indexed past its end (spec 2.1, 2.19) |
| `src/always_panics/makes.rs` | Records made or changed with known fields that break an `invariant`, which the interpreter works out (spec 7.3, 7.7) |
| `src/always_panics/powers.rs` | A unary `-`, `**` or a shift of known values that always panics, as `-low` with `low: Int8 = -128` or `1 << 64` (spec 1.8) |
| `src/always_panics/rounds.rs` | A `for` over a range the compiler knows: its body sees each round's value, so a round that always panics is found (spec 1.8) |
| `src/always_panics/contracts.rs` | A call that always breaks a `require`, or a value that always breaks an `ensure` (spec 7.7) |
| `src/always_panics/reads.rs` | What each part of a contract reads, and whether it is known: a value, or a list's length (spec 7.7) |
| `src/always_panics/builtin_requires.rs` | A call that always breaks the `require` of a built-in the runtime keeps, as `gpu.run`'s count, from a table (spec 7.7) |
| `src/unwraps.rs` | A warning for `.unwrap()` outside tests (spec 2.7) |
| `src/written_keys.rs` | A warning for a key, a password or a token written in the program and given to the standard library (spec 8.7) |
| `src/costly_invariants.rs` | A warning for a change in a loop to a record whose `invariant` walks a collection (spec 7.3) |
| `src/deprecated.rs` | Calls to a deprecated function warn with its message (spec 12.6) |
| `src/never_runs.rs` | Code that never runs (spec 4.7): `match` arms that can't match; `never_runs/chains.rs`, an `else if` an earlier condition covers; `never_runs/loops.rs`, a `while` that never ends, and a `for` over `0..=xs.len()` reading `xs[i]` (4.4) |
| `src/gpu_fit.rs` | Whether a plain `fn` would fit the GPU's rules, for the message when a `gpu fn` calls one |
| `src/secrets.rs` | Secrets (spec 2.11, 8.7): where a secret may go, and a secret returned without `-> secret` |
| `src/std_crypto.rs` | The signatures of `std.crypto`'s hashes (spec 14.19), whose digests' lengths are in their types; its other functions are in the built-in catalog |
| `src/scoped.rs` | Blocks given to a call (spec 4.8): which calls take one, their arguments, and the error for one without its block |
| `src/std_devices.rs` | The signatures of the clipboard's built-in functions (spec 14.17); serial ports' are in the built-in catalog |
| `src/std_app.rs` | The signatures of `std.app`'s built-in functions: folders, crash reports and dialogs (spec 14.30); `FileWriter`'s, `FileReader`'s and `Watcher`'s are in the built-in catalog |
| `src/std_log.rs` | The signatures of `std.log`'s built-in functions: metrics, the trace's id and `traceparent` (spec 14.12) |
| `src/std_process.rs` | The signatures of `std.process`'s built-in functions, by the child's number (spec 14.23) |
| `src/std_window.rs` | The signatures of `std.input`'s built-in functions (spec 14.26) and `std.font`'s (14.31); `std.window`'s, `std.audio`'s and `std.image`'s are in the built-in catalog |
| `src/cli_parse.rs` | `cli.parse<T>()` (spec 14.6): a record of options, or a union of commands |
| `src/literals.rs` | Tagged literals (spec 10.15): a `literal` declaration's type and checker, and each literal kept, with its text, for its checker |
| `src/tagged_templates.rs` | A tagged template's `{…}` parameters (spec 10.15, decision 0142), each converted to the tag's `P` |
| `src/test_fakes.rs` | A `test` block's `with Window = fake(events: [...])` (spec 11.8), and the arguments the fakes of `System`, `Ai` and `Env` take |
| `tests/types.rs` | Valid programs pass; each mistake gets its message on the right line |
| `tests/int_types.rs` | `Int<bits: n>`, `UInt<bits: n>` and `Int<range: a..=b>` (spec 2.1): right code passes, and each mistake gets its message |
| `tests/std_messages.rs` | Messages in programs that use the standard library, compiled with it as the driver adds it |
| `tests/chain_steps.rs` | Each step of a chain marked loud or quiet, and safe or able to fail or panic (spec 6.1) |
| `tests/coverage_random.rs` | Thousands of random matches against a model that lists every value: refused only when they miss one (spec 4.3) |
| `tests/clock_reads.rs` | Which functions read the clock, through what they call; a function's examples don't count (spec 7.6, 11.5) |
| `tests/compound_pairs.rs` | `x op= v` against `x = x op v` for every operator and pair of types, in a variable, a field, an item, a tuple and a dict: refused alike (spec 1.8) |
| `tests/method_calls.rs` | Which declared method each method call reaches (a type's own, an `extend`'s, an interface's, a static one), for an editor; built-in methods aren't recorded |
| `tests/warnings.rs` | Warnings on the right line, and none where the code is fine (spec 1.8, 3.3, 5.2) |
| `tests/from_other_languages.rs` | Habits from other languages (`===`, `null`, inheritance, `2nd_place`, …) get one clear error that says what Kavach does instead |
| `tests/gpu_messages.rs` | A `gpu fn` calling a plain `fn` says whether it fits the GPU's rules, or what keeps it off; the checker lists each `gpu.pipeline` call (15.3) |
| `tests/spec_sync.rs` | Every conformance test and example: no false errors, and on each line marked `// error:` exactly one error, holding the marker's text |
