# compiler/lower (`kavach-lower`)

Lowering: a checked program to [KIR](../kir/README.md), the form the code generators read. Lowering reads the checker's type for every expression (`Compiled::expr_types`).

KIR grows step by step. Anything outside the supported subset is reported as `Unsupported` with its line, never compiled wrongly; the interpreter still runs such programs.

**Supported now:** every conformance test and example the interpreter runs: `tools/cli/tests/native.rs` lowers each one, and fails on any gap. A type missing from the checker's table is a compiler bug, reported as `Unsupported` at its line, never lowered as `()`.

A lambda written into a list method is inlined. Any other function value is a closure: its own function plus a heap object with the function's address and copies of the values it uses (spec 3.3).

Generic functions are compiled once per set of type arguments (monomorphization, `lower_generic.rs`), so each copy is as fast as hand-written code.
**Passes.** After lowering, `passes::finish` (`src/passes.rs`) runs the [passes](../passes/README.md). Their order is set there, step by step, with a comment on each step that must come before or after another; the passes' own README says what each one does. Section 6 of the [compiler review](../../docs/architecture/compiler-review.md#6-the-passes-pipeline-kirsrcpassesrs) says which passes a program needs and which only make it faster. `lower_with` reads `KAVACH_PASSES` once into a `PassSet`, which `passes::finish` follows. Lowering keeps it too (`Lowerer::passes`): each speedup made while lowering (`lambdas`, `map_in_place`, `group_sums`, `get_or`, `task_fields`, `extend`, `shared_fields`) runs only when the set has it on, and otherwise takes the plain lowering beside it. Tests: `src/passes/tests.rs`.

| File | Job |
|---|---|
| `src/lib.rs` | The crate: its modules, `lower`, `lower_with`, `library` and `Unsupported` |
| `src/types.rs` | KIR types for checker and written types; the shape table |
| `src/written_types.rs` | The KIR type of a type written in the source |
| `src/lower.rs` | The file: the lowering state, its items, functions and methods, `main`, and the finished program |
| `src/lower_fn.rs` | One function: its parameters (with `self` and a generic instance's types), its body, and its contracts' checks |
| `src/lower_body.rs` | What lowering every body uses: lines and text, locals and names, coercion (optional wrapping, interface boxes), blocks, `ensure` checks |
| `src/lower_stmt.rs` | Statements: `const`, assignment to fields, loops |
| `src/lower_destructure.rs` | Destructuring in `const` and `let` (spec 1.12): lists, maps, records, nested patterns, defaults |
| `src/lower_tuple_assign.rs` | Tuple assignment, `(a, b) = (b, a)` (spec 1.14): each value into a local of its own first, then each place set, left to right |
| `src/lower_labels.rs` | Labeled loops (spec 4.6, decision 0054): `break outer` and `continue outer` through a flag |
| `src/lower_arena.rs` | `arena { … }` (spec 6.3): the block's values freed together, after the tasks spawned in it end |
| `src/lower_print.rs` | `print(a, b, sep: s, end: e)` (spec 1.10): piece by piece with the usual line end, else the line made as text and written whole, shown at once |
| `src/lower_expr.rs` | Expressions and text interpolation; a missing type from the checker is an error at its line (tests in `src/lower_expr/tests.rs`) |
| `src/lower_names.rs` | Names: locals and constants, functions as values, variants, number parameters (spec 2.9), fields inside an `invariant`, and the words of an agent's `limit` rules |
| `src/lower_if.rs` | `if`, `if let`, `match` and blocks, as values or as statements |
| `src/lower_calls.rs` | Calls to named functions, and their arguments |
| `src/lower_order.rs` | The order things are worked out in (spec 3.10): arguments and fields written out of order go into locals first; a place's keys once |
| `src/lower_inout.rs` | `inout` parameters (spec 3.9, decision 0038): copied in, and copied back out through the tuple the function returns |
| `src/lower_fn_errors.rs` | Function values that can fail (spec 3.4, 5.2, decision 0085): closures that return a value and an error |
| `src/lower_methods.rs` | Method calls: user methods, through interface values (2.15), and fields holding functions (3.4) |
| `src/lower_value_methods.rs` | Built-in methods that are one run-time operation each: those the catalog gives an op (with tasks' and channels'), then sockets, optionals and whole numbers |
| `src/lower_c.rs` | C functions (`extern c`, spec 10.7): a function with no body, called as the C symbol of its name; calls through a `Ptr` to a function, and C variables' addresses |
| `src/lower_c_entry.rs` | What C calls for a callback taking a `Shared` or a record (spec 10.7): a function made to take them as C passes them |
| `src/lower_c_export.rs` | What C calls for a library's export taking or giving records by value (spec 10.10, decision 0228): a function made to take them as C passes them, with the descriptor the backends follow |
| `src/lower_c_layout.rs` | Records and C unions laid out as C lays them out (spec 6.4, 10.7), records and unions inside too; a union made from one field |
| `src/lower_ptr.rs` | Raw memory (`Ptr<T>`, spec 6.4): `alloc`, `free`, the address of a `read` or `write`, records laid out as C structs, `p.text()`; text copied for a C call, and callbacks as bare addresses (10.7) |
| `src/lower_ptr_syntax.rs` | C's pointer syntax on `Ptr<T>` (spec 6.4): `*p`, `p[i]` and `p + n`, the loads and stores of `lower_ptr.rs` |
| `src/lower_c_records.rs` | Records to C and back by value (spec 10.7): copied into C memory and passed as `c_abi.rs` says, through `RtOp::CallC` |
| `src/lower_schema.rs` | `json.schema<T>()` (spec 2.12): the schema worked out at compile time, built as a constant `Json` |
| `src/lower_tls.rs` | `net.connect_tls` and `net.listen_tls` (spec 14.10): the arguments in place, in the runtime's three operands |
| `src/lower_data.rs` | Records, variants, fields, invariants |
| `src/invariant_checks.rs` | A record's invariants checked after a change in place (spec 7.3): only the clauses that read the changed field |
| `src/distinct.rs` | Distinct types (spec 2.21): lowered as the value they hold, at no cost |
| `src/lower_enums.rs` | Enums (spec 2.6): `Type.all()`, `Type.parse`, `Type.from`, `v.name()` and `v.value()` as plain code |
| `src/lower_display.rs` | `Display` (spec 1.11): each type's `display` registered with the runtime at the program's start |
| `src/lower_drops.rs` | Registers each `Drop` type's `drop` at the program's start (spec 6.1) |
| `src/drop_holders.rs` | Whether a value may hold a `Drop` value, in the copy of a generic function being made |
| `src/lower_match.rs` | `match` and patterns, including `ok`/`err` |
| `src/lower_markup.rs` | A tag's content (spec 1.16): the items each `Content` pushes onto `children`, as the checker planned them |
| `src/lower_error_values.rs` | The error a `catch` or a `match` names, without its `context` where it is read as its own type (spec 5.7), and an error made a union's member by `try` and `fail` (5.2) |
| `src/lower_errors.rs` | Calls that can fail, `try`, `catch`, `fail`, `context`, and an unhandled `MemoryError` as a panic (spec 5.10) |
| `src/lower_lambda.rs` | Inlined lambdas, list methods that take them, `Shared.update` |
| `src/lower_lambda/list_loops.rs` | A list's methods that take a lambda, as one loop over the list |
| `src/lower_lambda/range_loops.rs` | Those methods over a range written where it is read, with the quiet `map` and `filter` steps before them that can't fail: one loop counting through the range, no list, whichever passes are on (spec 6.1) |
| `src/lower_lambda/bodies.rs` | `flat_map`'s inner loop, and a lambda's body of statements |
| `src/lower_lambda/exact_sums.rs` | A list's `sum(f)` of floats (spec 14.2, decision 0135): an exact sum, handed to the runtime in batches |
| `src/lower_set_loops.rs` | A set's `any`, `all`, `sum`, `count`, `find`, `map` and `filter` (spec 2.2), as the list loop over its items |
| `src/lower_concat.rs` | `xs + ys` and `xs += ys` on lists, as pushes (spec 2.2), and a list in a field or an item changed in place |
| `src/lower_take_out.rs` | `xs.pop()`, `xs.remove(at)` and `xs.remove_many(places)` on lists: what they take, and the shorter list (spec 2.2, 14.2) |
| `src/lower_draw.rs` | `gpu.pipeline(v, f)` and a frame's draws (spec 15.3) |
| `src/lower_pipeline_maker.rs` | `lower_with_pipelines`: one function, kept, that makes every pipeline the checker found, so `kavach test` writes the shaders of one made in a `test` block or a method (spec 11.5) |
| `src/lower_gpu_choice.rs` | Choosing a GPU (spec 15.6): `xs.map(f, on: device)` inside a `GpuPlace` scope, a `gpu(n) fn`'s `// gpu n` kernel line, and `GpuStart` at the program's start |
| `src/lower_range.rs` | A range a list method reads, built as the list of its numbers (spec 2.2) |
| `src/lower_range_reads.rs` | What a range answers from its ends, with no list: `contains`, `len`, `last` (spec 2.2) |
| `src/lower_range_size.rs` | A range's list past 1 GB: a panic (spec 5.6), or the `MemoryError` of a `to_list()` whose error is read (spec 5.10) |
| `src/lower_range_value.rs` | A range held in a value (spec 2.2): the hidden record `<range>`, made, and read as the list of its numbers by a `for` and the list methods |
| `src/lower_slices.rs` | Indexing and slicing (spec 2.19): `x[#k]`, `x[a:b:step]` and setting a slice, worked out by the runtime |
| `src/lower_streams.rs`, `lower_stream_loop.rs`, `lower_stream_slice.rs`, `lower_stream_kept.rs` | Streams (spec 2.22): a chain read where it is written as one loop, a slice in it, and steps kept as a value |
| `src/lower_chain.rs` | Chained comparisons, `a < b <= c` (spec 1.8, decision 0040): each operand once, left to right, stopping at the first pair that fails |
| `src/lower_power.rs` | `a ** b` (spec 1.8): floats through `math.pow`'s op, whole numbers through `IntPow`, which panics when the result doesn't fit |
| `src/lower_ops.rs` | The operator interfaces' methods on numbers and text (spec 2.16): a generic `a + b` is one instruction in each copy |
| `src/lower_convert.rs` | `Int(text)` and the other conversions from text (spec 2.1): a checked literal becomes its value, other text is read while running |
| `src/lower_text.rs` | Built-in methods the catalog gives an op (decision 0168): finding the op, and the operands the catalog doesn't spell out |
| `src/lower_views.rs` | Text views and builders (spec 2.18): text in native code for now; a builder's `push` grows it in place, `insert`, `replace` and `remove` join the parts around the change |
| `src/lower_ext.rs` | A method's `self` type, and methods added to lists, maps, sets and rings with `extend<T> [T]` (spec 2.5), made once per item type |
| `src/lower_consts.rs` | Module constants (spec 1.13): a function each, called at each read and all at the program's start |
| `src/lower_reflect.rs` | `std.reflect`'s answers (spec 14.32), worked out while compiling: a `Bool`, or JSON read by `std.reflect`'s own functions |
| `src/lower_lambda/scan.rs` | What a lambda's body reads and changes, so a lambda changes only copies |
| `src/lower_lambda/called.rs` | Lambdas and functions called, not inlined: a named function, and a lambda with a `return` of its own (spec 3.3) |
| `src/lower_generic.rs` | Generic functions: type arguments and instances |
| `src/lower_whole.rs` | Whole numbers with their own limits (`Int<bits: 24>`, `Int<range: 1..=65535>`, spec 2.1): operators, conversions and methods that check the limits; a type wider than 64 bits as `BigInt`s the runtime works on |
| `src/lower_places.rs` | `Decimal<digits: 10, places: 2>` (spec 2.1): each operator's result and each conversion rounded to the places and checked against the digits |
| `src/lower_whole_generic.rs` | A generic function given such a number, or a type that holds one: a copy of its own, which checks `T`'s limits in its operators and where it reads a `T` |
| `src/lower_sizes.rs` | Numbers in types (spec 2.9): limits from a type, `try List<Int, max: 2>(xs)`, `Ring<T, max: n>(…)`, number parameters |
| `src/lower_numbers.rs` | Methods of numbers: `abs`, `min`, `max`, `clamp`, `div_floor`, `mod` (spec 14.2) |
| `src/lower_number_text.rs` | `x.text(places:, thousands:)` on a number (spec 14.2): its text with the places asked for, then its thousands parted |
| `src/lower_std.rs` | The standard library: `std` modules, more methods, sets (spec 14) |
| `src/lower_base64.rs` | `std.base64` (spec 14.20): its two ops, flags in place |
| `src/lower_bytes.rs` | `b.read<T>(at, big_endian)` and `Bytes.of<T>(n, big_endian)` (spec 2.13): their ops, the flag given in place |
| `src/lower_bytes_text.rs` | `b.text(start, end)` and `b.slice(start, end).text()` (spec 2.13): one op, the text copied once |
| `src/lower_assert.rs` | `assert` (spec 11.8): a failing comparison shows both sides, each worked out once |
| `src/lower_frozen.rs` | `x.freeze(key: k)` and `f.unfreeze(key: k)` (spec 2.20): the sealed value made as the hidden record `Sealed<T, K>`, its key checked, its value given back |
| `src/lower_statics.rs` | Calls through a built-in type's name: `Set.of`, `List`/`Map`/`Set.capacity` (spec 2.2), `Ptr.from_int`, `Bytes.of`, `Float.from_bits` |
| `src/lower_every.rs` | `for tick in time.every_ms(ms)`: a loop whose rounds each wait for their start (spec 14.4) |
| `src/lower_iface.rs` | Interface values (spec 2.15): a box of the value, its type and one closure per method; calls through the box |
| `src/lower_members.rs` | Inline unions (spec 2.6): a union shape with a variant per member, values made members, narrowed names read out, and `x is T` (2.15) |
| `src/lower_loaded.rs` | Libraries loaded while running (spec 10.7): `open`'s body, which loads the library and finds each function, and each C function's, a call through the address it keeps; a call the program writes is made there, its arguments given as to a linked C function (callbacks, UTF-16 text) |
| `src/lower_json.rs` | `Json` literals, `j["key"]`, and `std.json` calls (spec 2.12) |
| `src/lower_json_wholes.rs` | `json.decode` into a type holding whole numbers with their own limits, or a `Decimal<digits: d, places: p>`: the plan of where they are, passed to the decoder |
| `src/lower_json_decode.rs` | `json.decode<T>`, `json.decode_value<T>` and `json.items<T>` (spec 2.12): the runtime decodes by `T`'s shape, given its limits and record templates |
| `src/lower_json_checks.rs` | Invariants of decoded values (spec 2.12, 7.3, decision 0086): each record type's check registered before a `json.decode` |
| `src/lower_json_texts.rs` | `json.decode_texts<T>` and `json.encode_texts` (spec 2.12) |
| `src/lower_log.rs` | Logging (spec 14.12): each event's lowest level worked out when compiling, the `[log]` settings handed over at the start of `main`, OpenTelemetry export |
| `src/lower_cli.rs` | `cli.parse<T>()`: defaults and the record, around the runtime's parsing |
| `src/lower_agents.rs` | Agents (spec 8.3, 8.8): the record a started agent is, `start`, and each handler run with its agent on the runtime's stack |
| `src/lower_own_bodies.rs` | Capabilities that are their own implementation (spec 8.2): their bodies, reached only by a guarded call, and left out of native tests |
| `src/lower_agent_text.rs` | What the runtime is told of an agent at its `start`, as JSON: its settings, rules, approvals and the calls its guard checks (spec 8.3) |
| `src/lower_dispatch.rs` | Capability calls (spec 8.2): through the running agent, or `Denied` |
| `src/lower_guard.rs` | An agent's guarded call: its limits, approvals and implementation (spec 8.3) |
| `src/lower_limits.rs` | Its `limit` rules: what `sum`, `count`, `held`, `tokens` and `cost` read, and the loop that checks them |
| `src/lower_events.rs` | A send to an agent (spec 8.8, decision 0076): the event's function run through `AgentRun`, so a panic stops only the handler |
| `src/lower_durable.rs` | Durable agents (spec 8.5, decision 0025): the journal opened at `start`, events and guarded calls written to it, unfinished events run again |
| `src/std_ops.rs` | The op of each standard library function that is one op, its arguments as they are; `lower_std.rs` checks it first |
| `src/lower_scoped.rs` | Blocks given to a call (spec 4.8): the scope ops around the block, a leave before a `break` or `continue` out of it, and the functions holding one, which go back to their starting depth however they end |
| `src/lower_replay.rs` | Events run again after a restart: each a task that `start` waits for until it ends or waits for a person (decision 0072) |
| `src/lower_ai.rs` | `ask<T>` (spec 8.4): through the running agent's guard or straight to the model; the request with its schema, written when compiling |
| `src/lower_tagged.rs` | Tagged templates whose tag takes parameters (spec 10.15, decision 0142) |
| `src/lower_gpu.rs` | `list.map(f)` that may run on the GPU (spec 15.2): the runtime's `GpuMap`, or the same `map` on the CPU |
| `src/lower_gpu_range.rs` | `(a..b).map(f)` that may run on the GPU (spec 15.2): `GpuMap` gets the range's ends, not a list of its numbers |
| `src/lower_gpu_tables.rs` | Grouping and tables on the GPU (spec 15.5): a table's `filter` through its rows, and `GpuGroupSum`, the GPU's try at a sum per key |
| `src/lower_gpu_keys.rs` | Counts per key and first rows on the GPU (spec 15.5): `count_by`, `unique`, `unique_by` and `g.len()` or `g.count(test)` per key try `GpuGroupCount` or `GpuUnique`, then the CPU |
| `src/passes.rs` | The passes after lowering, in order: files and tasks, inlining, dropping what no root reaches, then each function's own (tests of the lowering speedups' switches in `src/passes/tests.rs`) |
| `src/library.rs` | What a library exports (`pub fn`s C can call) and its C header (spec 10.10) |
| `src/library_json.rs` | What each export takes and gives, and the wrappers of exports whose values cross as JSON (decision 0221) |
| `src/library_struct.rs` | Records that cross a library's C interface by value: their C struct layout and the header's `typedef`s (decision 0228) |
| `src/collect.rs` | Lowering every function; one native code can't lower yet stops the build only when the program reaches it |
| `src/lower_optional.rs` | `a ?? b`: one map lookup when it can be, and `x ?? break` |
| `src/lower_closure.rs` | Function values: closures, named functions as values, calls through them |
| `src/lower_process.rs` | `spawn process f(args)` (spec 9.8): a task whose thunk runs the call in a child, and in the child an entry per call, run instead of the program |
| `src/lower_tasks.rs` | `spawn` as a task body, a thunk and a closure; functions that spawn wait for their tasks (spec 9), and functions with `uses Fs("folder")` keep file access inside it (spec 8.1); `parallel_map` in `src/lower_tasks/parallel_map.rs`, `for v in receive` in `src/lower_tasks/channels.rs`; the task's function in `src/lower_tasks/body.rs`, a spawned call's field-path arguments read before the task in `src/lower_tasks/args.rs` |
| `src/lower_tasks/fields.rs` | A task given only the fields of a captured record it reads (spec 9.1), not the whole record; a GPU `map`'s lambda too, so the fields go to the GPU as numbers (spec 15.2) |
| `src/lower_threads.rs` | `on threads(n) for …` (spec 4.9): each round a `spawn thread` task, at most `n` at once, its slot writes and sums applied in round order |
| `src/lower_round.rs` | The task one round of an `on threads` loop runs, and what the loop does with it when it is waited for |
| `src/lower_selected.rs` | `std.crypto` and a WebSocket's handshake: one op per family, the function chosen by its number |
