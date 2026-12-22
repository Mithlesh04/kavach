# compiler/passes (`kavach-passes`)

The passes over [KIR](../kir/README.md) after lowering. Each takes KIR and gives KIR; none reads the syntax tree or the checker. [`lower/src/passes.rs`](../lower/src/passes.rs) runs them in order. The tests lower small programs with [`kavach-lower`](../lower/README.md) (a development dependency) and look at what a pass made.

**Turning passes off.** `KAVACH_PASSES` (spec 10.11) chooses which of the passes that only make a program faster run: `all` (the default), `none`, or a list such as `-sroa,-fuse` or `none,+inline`, read left to right. `kavach-lower`'s `lower_with` reads it once into a `PassSet` (`src/pass_set.rs`), which `passes::finish` follows; no pass reads the environment itself. The passes a program needs always run: files and tasks, the call lines of the standard library, the NaN watch, `prune`, the `Drop` scopes, the log, stop points and cancel checks, and `exits`. `none` keeps `moves` too, as without it a loop that grows a list copies it each round; `-moves` turns it off. The speedups made during lowering have names in the same list, so `none` turns them off too, each falling back to a plain lowering with the same result: `lambdas` (a lambda written into a list's or a set's method inlined, and a named function there called directly; off, a closure is made and called), `map_in_place` (`ps = ps.map(f)` in place), `group_sums` (sums per key in one loop, `grouped_sums.rs`), `get_or` (the one-lookup `??`), `task_fields` (a task given only the fields it reads) `extend` (`xs += ys` pushing onto `xs`) and `shared_fields` (`s.get().a` reading only the field under the lock, and copying only it). `none,+lambdas` turns one back on, to find which one a mismatch comes from. Some speedups have no plain lowering and stay on: `xs + ys` as pushes (there is no other way to join lists), text and builders growing in place (the runtime's choice), the layout of lists, and LLVM's own optimizations; the GPU or CPU choice for `map` has its own switch, `KAVACH_GPU=off`. `tools/cli/tests/passes_off.rs` checks that programs print the same with `none` as with every pass.

| File | Job |
|---|---|
| `src/lib.rs` | The crate: one module per pass, and `PassSet` |
| `src/pass_set.rs` | `PassSet`: which optional passes run, read once from `KAVACH_PASSES` and `KAVACH_SROA_ONLY` |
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
| `src/cancel.rs` | Cancellation (spec 9.6): after each wait, and each call that can wait, a check that returns when the task is cancelled; in a function that spawns, after the wait for its tasks |
| `src/caller_lines.rs` | A panic in the standard library's code points at the program's call (spec 5.6): each call of a library function that can panic sets its thread's call line, and sets it back after (tests in `src/caller_lines/tests.rs`) |
| `src/inline/guard.rs` | Copying a function's quick exit in front of its calls |
| `src/jam.rs` | Unroll and jam of loops that sum an inner loop (building in `src/jam/build.rs`, tests in `src/jam/tests.rs`) |
| `src/gpu_stay.rs` | GPU `map` results kept in a local, or read only by a GPU op, stay on the GPU; other reads of the local fetch them first |
| `src/gpu_stay/run.rs` | A `gpu.run`'s lists stay on the GPU: neither the run nor its loop on the CPU fetches them (spec 15.7) |
| `src/gpu_stay/tests.rs` | Which reads of a list kept on the GPU fetch it |
| `src/gpu_tensors.rs` | Tensors on the GPU (spec 15.10, decision 0255): a program with no other GPU work keeps them on the CPU and links no GPU code; otherwise every read of a tensor's numbers fetches them first |
| `src/gpu_tensors/tests.rs` | Which programs reach the GPU's tensor operations, and which reads fetch |
| `src/gpu_later.rs` | A loop's `total += xs.map(f).sum(g)` doesn't wait for the sum: its statement runs later, in order (tests in `src/gpu_later/tests.rs`) |
| `src/gpu_later/fits.rs` | Which statements of a loop can run later (spec 15.2) |
| `src/fuse.rs` | Fusing list pipelines over a list or range into one loop, with the steps run again one at a time as a fallback (tests in `src/fuse/tests.rs`) |
| `src/fuse/slow.rs` | A fused loop's slow block: the steps run again one at a time with no lists, so a failure is the first step's (spec 6.1); which consumers may stop early |
| `src/fuse/hoist.rs` | A chain written as one expression pulled apart into one stage per `const`, the shape fusing matches |
| `src/ranges.rs` | Value ranges of integer locals, narrowed by the `if`s and `Check`s before a use; removes checks they prove unnecessary, and divides in 32 bits what fits (what `a op b` ranges to, and what it rewrites, in `src/ranges/arith.rs`, where `(acc + v) % m` with `acc` in `0..m` becomes `acc + v % m` less at most one `m`, so a loop's running total waits for no division; a branch's condition holds until the branch sets its local; a counted loop's accumulators bounded by its rounds in `src/ranges/accumulate.rs`, also when a step is a remainder or `version.rs` made two copies of the loop, tested in `src/ranges/accumulate/tests.rs`; other tests in `src/ranges/tests.rs`) |
| `src/ranges/interval.rs` | Ranges of integer values, and what a branch's condition says about a local's range |
| `src/prefetch.rs` | Prefetching the list and map reads a loop will make, when the index comes from a pure recurrence |
| `src/moves.rs` | Moves at a variable's last use (a liveness pass); tests in `src/moves/tests.rs` pin the order of operands it assumes (spec 3.10) |
| `src/exits.rs` | Values computed before an early exit in the same expression (`f(s, try g())`) kept in locals, so leaving releases them; tests in `src/exits/tests.rs` |
| `src/no_result.rs` | Where a function, or a block whose value is used, would come to its end without the value it must give (spec 4.1), the program stops with an internal compiler error. The checker refuses such a program, so this is never reached; it runs first, on every function |
| `src/nan_watch.rs` | The NaN watch (spec 5.9): with it on, each float operator and `std.math` call of the program's own code goes through the runtime, which panics at a `NaN`; with it off the pass doesn't run |
| `src/par.rs` | Loops written `on cores` (decisions 0031, 0126): finds the eligible ones, with their `cores(n)`, also inside `if`s and inlined function bodies, and `for (i, x) in xs.enumerate()` as the counted loop it is, and outlines each into a chunk function the runtime fans out (`kv_par_for`), the loop as written behind it |
| `src/par/analyze.rs` | Which loops are eligible: the body does arithmetic, reads lists and writes lists this function made and never shared; or it is a sum (`acc += v`, or `acc = (acc + v) % m` with `v` never negative) |
| `src/par/chunk.rs` | A plain loop's chunk function and call site; a grid's rows go to `kv_par_for_rows` with their width |
| `src/par/rows.rs` | A grid's rows: `out[i * w + j]` in an inner `for j in 0..w`, also as the two copies `version.rs` makes under an `if` |
| `src/par/reduce.rs` | A sum's chunk function and call site: partial sums per slot, with prefix bounds so an overflow still panics at its round |
| `src/par/exact.rs` | `on cores xs.sum(f)` of floats: an exact sum for each grab, its address in its slot, merged after the loop (`ExactMerge`) |
| `src/prune.rs` | Only functions reachable from the entry are kept (decision 0024) |
| `src/unrecurse.rs` | Adding self-recursion as a bounded accumulator loop, the code as written as its fallback |
| `src/unrecurse/counted.rs` | A recursion counting a parameter down by one to zero, as a counted `for` loop |
| `src/devirt.rs` | Calls through once-stored function-valued fields become direct calls |
| `src/drop_scopes.rs` | Values holding a `Drop` value end at the end of their block, last made first, and waiting `drop`s run at each statement boundary |
| `src/drop_scopes/depths.rs` | Where the value of a call that can fail ends: the innermost block that holds every mention of it, past the blocks the compiler wrapped the call in |
| `src/version.rs` | Loop versioning: a loop that multiplies by a local it never changes gets a copy without checks, run when a test before it shows the local is small; the copy may have locals of its own (`src/version/own.rs`), so its ranges don't mix with the loop as written (tests in `src/version/tests.rs`) |
