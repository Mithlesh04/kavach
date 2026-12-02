# compiler/kir (`kavach-kir`)

KIR, the Kavach IR: a small, typed, structured form of a checked program, between the checker and the code generators. Lowering reads the checker's type for every expression (`Compiled::expr_types`).

KIR grows step by step. Anything outside the supported subset is reported as `Unsupported` with its line, never compiled wrongly; the interpreter still runs such programs.

**Supported now:** every conformance test and example the interpreter runs: `tools/cli/tests/native.rs` lowers each one, and fails on any gap. A type missing from the checker's table is a compiler bug, reported as `Unsupported` at its line, never lowered as `()`.

A lambda written into a list method is inlined. Any other function value is a closure: its own function plus a heap object with the function's address and copies of the values it uses (spec 3.3).

Generic functions are compiled once per set of type arguments (monomorphization, `lower_generic.rs`), so each copy is as fast as hand-written code.

**Passes.** After lowering, `passes::finish` (`src/passes.rs`) runs the passes. Their order is set there, step by step, with a comment on each step that must come before or after another; the table below says what each pass does. Section 6 of the [compiler review](../../docs/architecture/compiler-review.md#6-the-passes-pipeline-kirsrcpassesrs) says which passes a program needs and which only make it faster.

**Turning passes off.** `KAVACH_PASSES` (spec 10.11) chooses which of the passes that only make a program faster run: `all` (the default), `none`, or a list such as `-sroa,-fuse` or `none,+inline`, read left to right. `lower_with` reads it once into a `PassSet` (`pass_set.rs`), which `passes::finish` follows; no pass reads the environment itself. The passes a program needs always run: files and tasks, the call lines of the standard library, the NaN watch, `prune`, the `Drop` scopes, the log, stop points and cancel checks, and `exits`. `none` keeps `moves` too, as without it a loop that grows a list copies it each round; `-moves` turns it off. Some speedups happen during lowering and stay on (lambdas inlined into list methods, sums per key in `grouped_sums.rs`, the one-lookup `??`), as do LLVM's own optimizations. `tools/cli/tests/passes_off.rs` checks that programs print the same with `none` as with every pass.

| File | Job |
|---|---|
| `src/ir.rs` | The KIR types, including heap shapes (`Shape`) |
| `src/lib.rs` | The crate: its modules, `lower`, `Unsupported`, and the table of `std.crypto`'s functions |
| `src/list_layout.rs` | How a list lays out its items: flat records and tuples, packed small numbers, text in two words |
| `src/c_abi.rs` | How this machine's C passes a `struct` by value (Windows x64, x86-64 System V), and the descriptor the backends follow; `src/c_abi/tests.rs` checks the ABI documents' examples |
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
| `src/lower_value_methods.rs` | Built-in methods that are one run-time operation each: text, lists, dicts, `Bytes`, sockets, channels, optionals, whole numbers |
| `src/lower_c.rs` | C functions (`extern c`, spec 10.7): a function with no body, called as the C symbol of its name; calls through a `Ptr` to a function, and C variables' addresses |
| `src/lower_c_entry.rs` | What C calls for a callback taking a `Shared` or a record (spec 10.7): a function made to take them as C passes them |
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
| `src/lower_match.rs` | `match` and patterns, including `ok`/`err` |
| `src/lower_errors.rs` | Calls that can fail, `try`, `catch`, `fail`, `context` |
| `src/lower_lambda.rs` | Inlined lambdas, list methods that take them, `Shared.update` |
| `src/lower_lambda/list_loops.rs` | A list's methods that take a lambda, as one loop over the list |
| `src/lower_lambda/bodies.rs` | `flat_map`'s inner loop, and a lambda's body of statements |
| `src/lower_lambda/exact_sums.rs` | A list's `sum(f)` of floats (spec 14.2, decision 0135): an exact sum, handed to the runtime in batches |
| `src/lower_set_loops.rs` | A set's `any`, `all`, `sum`, `count`, `find`, `map` and `filter` (spec 2.2), as the list loop over its items |
| `src/lower_concat.rs` | `xs + ys`, `xs += ys` and `xs.pop()` on lists, as pushes and a cut (spec 2.2, 14.2) |
| `src/lower_draw.rs` | `gpu.pipeline(v, f)` and a frame's draws (spec 15.3) |
| `src/lower_gpu_choice.rs` | Choosing a GPU (spec 15.6): `xs.map(f, on: device)` inside a `GpuPlace` scope, a `gpu(n) fn`'s `// gpu n` kernel line, and `GpuStart` at the program's start |
| `src/lower_range.rs` | A range a list method reads, built as the list of its numbers (spec 2.2) |
| `src/lower_slices.rs` | Indexing and slicing (spec 2.19): `x[#k]`, `x[a:b:step]` and setting a slice, worked out by the runtime |
| `src/lower_chain.rs` | Chained comparisons, `a < b <= c` (spec 1.8, decision 0040): each operand once, left to right, stopping at the first pair that fails |
| `src/lower_power.rs` | `a ** b` (spec 1.8): floats through `math.pow`'s op, whole numbers through `IntPow`, which panics when the result doesn't fit |
| `src/lower_ops.rs` | The operator interfaces' methods on numbers and text (spec 2.16): a generic `a + b` is one instruction in each copy |
| `src/lower_convert.rs` | `Int(text)` and the other conversions from text (spec 2.1): a checked literal becomes its value, other text is read while running |
| `src/lower_text.rs` | Text methods that are one op each: `capitalize`, `words`, padding and the rest (spec 14.2) |
| `src/lower_views.rs` | Text views and builders (spec 2.18): text in native code for now; a builder's `push` grows it in place, `insert`, `replace` and `remove` join the parts around the change |
| `src/lower_ext.rs` | A method's `self` type, and methods added to lists, maps, sets and rings with `extend<T> [T]` (spec 2.5), made once per item type |
| `src/lower_consts.rs` | Module constants (spec 1.13): a function each, called at each read and all at the program's start |
| `src/lower_reflect.rs` | `std.reflect`'s answers (spec 14.32), worked out while compiling: a `Bool`, or JSON read by `std.reflect`'s own functions |
| `src/lower_lambda/scan.rs` | What a lambda's body reads and changes, so a lambda changes only copies |
| `src/lower_lambda/called.rs` | Lambdas and functions called, not inlined: a named function, and a lambda with a `return` of its own (spec 3.3) |
| `src/lower_generic.rs` | Generic functions: type arguments and instances |
| `src/lower_whole.rs` | Whole numbers with their own limits (`Int<bits: 24>`, `Int<range: 1..=65535>`, spec 2.1): operators, conversions and methods that check the limits; a type wider than 64 bits as `BigInt`s the runtime works on |
| `src/lower_whole_generic.rs` | A generic function given such a number: a copy of its own, whose operators on `T` check `T`'s limits |
| `src/lower_sizes.rs` | Numbers in types (spec 2.9): limits from a type, `try List<Int, max: 2>(xs)`, `Ring<T, max: n>(…)`, number parameters |
| `src/lower_numbers.rs` | Methods of numbers: `abs`, `min`, `max`, `clamp`, `div_floor`, `mod` (spec 14.2) |
| `src/lower_std.rs` | The standard library: `std` modules, more methods, sets (spec 14) |
| `src/lower_base64.rs` | `std.base64` (spec 14.20): its two ops, flags in place |
| `src/lower_bytes.rs` | `b.read<T>(at, big_endian)` and `Bytes.of<T>(n, big_endian)` (spec 2.13): their ops, the flag given in place |
| `src/lower_bytes_text.rs` | `b.text(start, end)` and `b.slice(start, end).text()` (spec 2.13): one op, the text copied once |
| `src/lower_assert.rs` | `assert` (spec 11.8): a failing comparison shows both sides, each worked out once |
| `src/lower_frozen.rs` | `f.unfreeze(key: k)` (spec 2.20): the sealed value's key checked, its value given back |
| `src/lower_statics.rs` | Calls through a built-in type's name: `Set.of`, `List`/`Map`/`Set.capacity` (spec 2.2), `Ptr.from_int`, `Bytes.of`, `Float.from_bits` |
| `src/lower_every.rs` | `for tick in time.every_ms(ms)`: a loop whose rounds each wait for their start (spec 14.4) |
| `src/lower_iface.rs` | Interface values (spec 2.15): a box of the value, its type and one closure per method; calls through the box |
| `src/lower_members.rs` | Inline unions (spec 2.6): a union shape with a variant per member, values made members, narrowed names read out, and `x is T` (2.15) |
| `src/lower_loaded.rs` | Libraries loaded while running (spec 10.7): `open`'s body, which loads the library and finds each function, and each C function's, a call through the address it keeps |
| `src/lower_json.rs` | `Json` literals, `j["key"]`, and `std.json` calls (spec 2.12) |
| `src/lower_json_wholes.rs` | `json.decode` into a type holding whole numbers with their own limits: the plan of where they are, passed to the decoder |
| `src/lower_json_checks.rs` | Invariants of decoded values (spec 2.12, 7.3, decision 0086): each record type's check registered before a `json.decode` |
| `src/lower_json_texts.rs` | `json.decode_texts<T>` and `json.encode_texts` (spec 2.12) |
| `src/lower_log.rs` | Logging (spec 14.12): each event's lowest level worked out when compiling, the `[log]` settings handed over at the start of `main`, OpenTelemetry export |
| `src/lower_cli.rs` | `cli.parse<T>()`: defaults and the record, around the runtime's parsing |
| `src/lower_agents.rs` | Agents (spec 8.3, 8.8): the record a started agent is, `start`, and each handler run with its agent on the runtime's stack |
| `src/lower_dispatch.rs` | Capability calls (spec 8.2): through the running agent, or `Denied` |
| `src/lower_guard.rs` | An agent's guarded call: its limits (`sum`, `count`), approvals and implementation (spec 8.3) |
| `src/lower_events.rs` | A send to an agent (spec 8.8, decision 0076): the event's function run through `AgentRun`, so a panic stops only the handler |
| `src/lower_durable.rs` | Durable agents (spec 8.5, decision 0025): the journal opened at `start`, events and guarded calls written to it, unfinished events run again |
| `src/std_ops.rs` | The op of each standard library function that is one op, its arguments as they are; `lower_std.rs` checks it first |
| `src/lower_scoped.rs` | Blocks given to a call (spec 4.8): the scope ops around the block, a leave before a `break` or `continue` out of it, and the functions holding one, which go back to their starting depth however they end |
| `src/lower_replay.rs` | Events run again after a restart: each a task that `start` waits for until it ends or waits for a person, and a send of the same event joining it (decision 0072) |
| `src/lower_ai.rs` | `ask<T>` (spec 8.4): through the running agent's guard or straight to the model; the request with its schema, written when compiling |
| `src/lower_tagged.rs` | Tagged templates whose tag takes parameters (spec 10.15, decision 0142) |
| `src/lower_gpu.rs` | `list.map(f)` that may run on the GPU (spec 15.2): the runtime's `GpuMap`, or the same `map` on the CPU |
| `src/passes.rs` | The passes after lowering, in order: files and tasks, inlining, dropping what no root reaches, then each function's own |
| `src/pass_set.rs` | `PassSet`: which optional passes run, read once from `KAVACH_PASSES` and `KAVACH_SROA_ONLY` |
| `src/library.rs` | What a library exports (`pub fn`s C can call) and its C header (spec 10.10) |
| `src/collect.rs` | Lowering every function; one native code can't lower yet stops the build only when the program reaches it |
| `build.rs` | Makes `RtOp` and `RtOp::ALL` from the op lists in `src/rt_op/ops/` |
| `src/rt_op.rs` | Built-in operations the runtime carries out (`RtOp`), as `build.rs` makes them |
| [`src/rt_op/ops/`](src/rt_op/ops/README.md) | The ops, one list per family: an op's code is its place in them |
| `src/rt_op/codes.rs` | The fingerprint of the op codes, and the code of each op |
| `src/rt_op/groups.rs` | What each op is like: whether it changes its receiver or can fail, and which runtime entry carries out its group |
| `src/rt_op/never_panic.rs` | The runtime calls and ops that never panic, which native code calls with no unwind edge (decision 0160) |
| `src/lower_optional.rs` | `a ?? b`: one map lookup when it can be, and `x ?? break` |
| `src/lower_closure.rs` | Function values: closures, named functions as values, calls through them |
| `src/lower_process.rs` | `spawn process f(args)` (spec 9.8): a task whose thunk runs the call in a child, and in the child an entry per call, run instead of the program |
| `src/lower_tasks.rs` | `spawn` as a task body, a thunk and a closure; functions that spawn wait for their tasks (spec 9), and functions with `uses Fs("folder")` keep file access inside it (spec 8.1); `parallel_map` in `src/lower_tasks/parallel_map.rs`, `for v in receive` in `src/lower_tasks/channels.rs`; the task's function in `src/lower_tasks/body.rs`, a spawned call's field-path arguments read before the task in `src/lower_tasks/args.rs` |
| `src/lower_tasks/fields.rs` | A task given only the fields of a captured record it reads (spec 9.1), not the whole record |
| `src/lower_threads.rs` | `on threads(n) for …` (spec 4.9): each round a `spawn thread` task, at most `n` at once, its slot writes and sums applied in round order |
| `src/lower_round.rs` | The task one round of an `on threads` loop runs, and what the loop does with it when it is waited for |
| `src/inline.rs` | Early returns to `if`/`else`; inlining small functions (tests in `src/inline/tests.rs`) |
| `src/sroa.rs` | Scalar replacement: a record local the function never shares, or a fixed-size list read at constant indexes, becomes one local per field |
| `src/sroa/rewrite.rs` | Scalar replacement's second half: every use of a split local rewritten to its per-field locals |
| `src/unused.rs` | Values nobody reads are not computed (spec 1.4): a quiet `let` never read is dropped |
| `src/coalesce.rs` | `a ?? b` moved into the branches of `a`, so no optional is built |
| `src/counters.rs` | A remainder by a constant of a counted loop's counter (`i % 7`) becomes a counter that wraps, after the loops on all cores are split off |
| `src/stop_points.rs` | Where a task stopped by `cancel()` or its time limit stops while it only computes (spec 9.6): each function's start and each loop round's, in programs that use either; never in code that runs on the GPU |
| `src/loop_lens.rs` | A length a `while` loop never changes (`data.len()` in its condition) read once before the loop |
| `src/tuple_lets.rs` | A tuple made only to be taken apart (an `inout` call's, once inlined) kept as one local per item |
| `src/checked_fits.rs` | A `checked_*` result on `Int`s that is only asked whether it is there and unwrapped makes no optional: whether it fits is one instruction, and the value the plain operation (S14) |
| `src/inout_stash.rs` | A function with `inout` parameters and a result besides, called directly, gives its value alone and leaves the `inout` values in thread slots for its caller, so no tuple is made (S11) |
| `src/loop_fields.rs` | A record's plain fields that a loop only reads and sets, kept in locals while it runs and set back after it |
| `src/whole_lines.rs` | A printed line comes out whole (spec 9.8): a `print` whose values call anything works them out before it writes |
| `src/borrows.rs` | A closure's function borrows its closure, and the captures it never changes: which functions and locals, for both backends |
| `src/cancel.rs` | Cancellation (spec 9.6): after each wait, and each call that can wait, a check that returns when the task is cancelled |
| `src/caller_lines.rs` | A panic in the standard library's code points at the program's call (spec 5.6): each call of a library function that can panic sets its thread's call line, and sets it back after (tests in `src/caller_lines/tests.rs`) |
| `src/inline/guard.rs` | Copying a function's quick exit in front of its calls |
| `src/jam.rs` | Unroll and jam of loops that sum an inner loop (building in `src/jam/build.rs`, tests in `src/jam/tests.rs`) |
| `src/gpu_stay.rs` | GPU `map` results kept in a local, or read only by a GPU op, stay on the GPU; other reads of the local fetch them first |
| `src/gpu_later.rs` | A loop's `total += xs.map(f).sum(g)` doesn't wait for the sum: its statement runs later, in order (tests in `src/gpu_later/tests.rs`) |
| `src/gpu_later/fits.rs` | Which statements of a loop can run later (spec 15.2) |
| `src/fuse.rs` | Fusing list pipelines into one loop, with the code as written as a fallback (tests in `src/fuse/tests.rs`) |
| `src/fuse/hoist.rs` | A chain written as one expression pulled apart into one stage per `const`, the shape fusing matches |
| `src/ranges.rs` | Value ranges of integer locals, narrowed by the `if`s and `Check`s before a use; removes checks they prove unnecessary, and divides in 32 bits what fits (what `a op b` ranges to, and what it rewrites, in `src/ranges/arith.rs`, where `(acc + v) % m` with `acc` in `0..m` becomes `acc + v % m` less at most one `m`, so a loop's running total waits for no division; a branch's condition holds until the branch sets its local; a counted loop's accumulators bounded by its rounds in `src/ranges/accumulate.rs`, also when a step is a remainder or `version.rs` made two copies of the loop, tested in `src/ranges/accumulate/tests.rs`; other tests in `src/ranges/tests.rs`) |
| `src/ranges/interval.rs` | Ranges of integer values, and what a branch's condition says about a local's range |
| `src/prefetch.rs` | Prefetching the list and map reads a loop will make, when the index comes from a pure recurrence |
| `src/moves.rs` | Moves at a variable's last use (a liveness pass); tests in `src/moves/tests.rs` pin the order of operands it assumes (spec 3.10) |
| `src/exits.rs` | Values computed before an early exit in the same expression (`f(s, try g())`) kept in locals, so leaving releases them; tests in `src/exits/tests.rs` |
| `src/nan_watch.rs` | The NaN watch (spec 5.9): with it on, each float operator and `std.math` call of the program's own code goes through the runtime, which panics at a `NaN`; with it off the pass doesn't run |
| `src/par.rs` | Loops written `on cores` (decisions 0031, 0126): finds the eligible ones, with their `cores(n)`, also inside `if`s and inlined function bodies, and `for (i, x) in xs.enumerate()` as the counted loop it is, and outlines each into a chunk function the runtime fans out (`kv_par_for`), the loop as written behind it |
| `src/par/analyze.rs` | Which loops are eligible: the body does arithmetic, reads lists and writes lists this function made and never shared; or it is a sum (`acc += v`, or `acc = (acc + v) % m` with `v` never negative) |
| `src/par/chunk.rs` | A plain loop's chunk function and call site; a grid's rows go to `kv_par_for_rows` with their width |
| `src/par/rows.rs` | A grid's rows: `out[i * w + j]` in an inner `for j in 0..w`, also as the two copies `version.rs` makes under an `if` |
| `src/par/reduce.rs` | A sum's chunk function and call site: partial sums per slot, with prefix bounds so an overflow still panics at its round |
| `src/prune.rs` | Only functions reachable from the entry are kept (decision 0024) |
| `src/unrecurse.rs` | Adding self-recursion as a bounded accumulator loop, the code as written as its fallback |
| `src/unrecurse/counted.rs` | A recursion counting a parameter down by one to zero, as a counted `for` loop |
| `src/devirt.rs` | Calls through once-stored function-valued fields become direct calls |
| `src/drop_scopes.rs` | Values holding a `Drop` value end at the end of their block, last made first, and waiting `drop`s run at each statement boundary |
| `src/version.rs` | Loop versioning: a loop that multiplies by a local it never changes gets a copy without checks, run when a test before it shows the local is small; the copy may have locals of its own (`src/version/own.rs`), so its ranges don't mix with the loop as written (tests in `src/version/tests.rs`) |
| `src/walk.rs` | Looking through KIR: whether any expression in a block matches a test |
| `src/encode.rs` | The shape table as text, carried inside executables |
| `src/lower_selected.rs` | `std.crypto` and a WebSocket's handshake: one op per family, the function chosen by its number |
