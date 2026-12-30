# 0183. A typed error for big allocations, a panic when not handled

- **Status:** Accepted (a maintainer chose the typed error and the unhandled panic, 2026-12-06)
- **Date:** 2026-12-06
- **Changes:** spec [5.6](../spec/05-errors.md#56-panics) and [5.10](../spec/05-errors.md#510-running-out-of-memory), [14.33](../spec/14-standard-library/33-tensor/README.md#making-tensors); to-do step 4, item 1, G12

## Context

Running out of memory is a panic in Kavach (spec 5.6): `(0..n).to_list()` past 1 GB, or a machine with no memory left. For most programs this is right: nothing sensible can be done, and handling it everywhere would bury the code.

AI work is different. A trainer picks a batch size, and the right one depends on the machine. PyTorch gives `torch.cuda.OutOfMemoryError`, and training scripts catch it and halve the batch. A server that makes a tensor per request wants to refuse that request, not stop. A maintainer chose (2026-12-06) that a **big** allocation becomes a typed error the program can handle, while small everyday allocations still panic, and that where a streamed form exists, the error's message names it instead of building the whole value.

Two things make this hard to fit into Kavach's errors (decision [0007](0007-errors-as-values.md)). A call that can fail must be handled with `try`, `catch` or `match` (spec 5.2). And `std.tensor` is written in Kavach, so its functions can only fail through their signature, `! E`. If `tensor.zeros` said `! MemoryError` under the usual rule, every script that makes a small tensor would need `try`.

## Decision

1. **`MemoryError` is a built-in error type** holding its message, as `SizeError` and `ParseError` are. Its message starts with `out of memory:`, as the panic's did.
2. **The calls that ask for one large block can fail with it**: a range's `to_list()` past the 1 GB of 5.6, and `std.tensor`'s `full`, `zeros`, `ones`, `eye`, `linspace`, `random` and `normal` when the system won't give the memory for their numbers. Everything else (pushes, joined text, records, small lists) still never fails: a refused small allocation means the machine is out, and the program ends as before.
3. **A call whose only error is `MemoryError` may go unhandled.** Written without `try`, `catch` or `match`, a failure there is a panic with the error's message, which is exactly what happened before. This is the one exception to "a failing call must be handled", and it is for a maintainer's review.
4. **No size threshold.** Which calls can fail is set by what they are (one block sized by a number the program gives), not by a number of bytes. A threshold (say 64 MB) would add a magic number, and a call would change behaviour across it; the calls above are large when it matters and cheap to check when not.
5. **The streamed form is named in the message.** A range's message says that a chain reads its numbers one at a time, with no list (spec 6.1). The same holds for whole-file and whole-JSON reads once streams are built (decision [0177](0177-streams.md)).
6. **GPU memory never fails a call.** Lists on the GPU already move out when its memory is short, and work goes to the next device or the CPU (spec 15.6, 15.7), so there is no GPU buffer to fail.
7. **Peak memory.** `process.peak_bytes()` (14.23) already gives the program's peak for a run's record. A task's own peak is an open question (spec 5, Open questions): it costs every allocation a little, and needs a rule for values freed by another task.

`std.tensor` gets its memory through `room_for(n)`, a built-in only the standard library may call (as `random_ints`): an empty list with room for `n` items, made at once, or a `MemoryError` when the system refuses or the size doesn't fit. The tensor's numbers are then pushed into that room.

## Consequences

- A trainer writes `tensor.zeros<Float32>([rows, 4096]) catch _ => smaller(rows)`. A script writes `tensor.zeros<Float32>([2, 3])` as before.
- Generated tests of the tensor functions end at once on a huge shape, with a declared error, instead of running out their budget.
- On Linux, which may give memory it can't back, a block can be given and the program ended later while it is filled (code 137). The spec says so; a program that must not be ended compares with `system.memory().available` first.
- A reader can't tell from a call alone that it may panic, as with `Int8(300)`; the signature says `! MemoryError`.

## Alternatives considered

- **Every such call needs `try` or `catch`**, as any other failing call. Most consistent, but every small tensor in every script, test and example would need it, and most programs can do nothing better than panic.
- **Two names for each call**: `tensor.try_zeros` (fails) beside `tensor.zeros` (panics). Keeps the rule without exception, but doubles the tensor API and breaks "one name per job" (spec 14.2).
- **"Under `try`" for the standard library only**, as a number conversion fails with a `SizeError` only under `try` (spec 2.1). The same for the caller, but a function written in Kavach has no way to know it is called under `try`, so it needs a mechanism only the compiler's own built-ins have, and a package (a model loader) couldn't offer the same.
- **A size threshold** (allocations of 64 MB or more fail, smaller ones panic). Rejected as above: a magic number, and two behaviours for one call.
- **A per-task memory budget** that turns any allocation past it into an error. Bigger: every allocation pays for the check, and an error can come from any line. It belongs with `limit` for durable jobs (to-do G11).

## Note, 2026-12-06

A maintainer chose the limit for `std.tensor`'s making functions: the machine's physical memory, as `system.memory().total` reports it (spec 14.25). Past it, or when the system refuses the block, they fail with a `MemoryError`. Kavach's allocator now gives a refused block back to `room_for` as a refusal, instead of ending the program; every other refused allocation still ends it (spec 5.6). This replaces a 1 GB cap built first, which kept model weights over 1 GB out of tensors.
