# 0168. One built-in catalog

- **Status:** Accepted (compiler architecture is among a maintainer's priorities)
- **Date:** 2026-12-02
- **Changes:** `compiler/kir` (`build.rs`, `build/catalog.rs`, `src/catalog.rs`, `src/rt_op/ops/*.ops`), `compiler/checker`, `compiler/lower`, `compiler/interp`. Rewrite R2 of the [compiler review](../architecture/compiler-review.md#rewrites-worth-a-decision-record)

## Context

Each built-in method and standard library function was written in four or five places: its signature in the checker (`builtin_methods.rs`, `more_methods.rs`), its name in the checker's list for code completion (`method_names.rs`), the interpreter's match on its name, lowering's match from its name to an `RtOp`, and the runtime. The lists drift. Commit `04139d930` fixed one such drift; the test that guarded `method_names.rs` had itself stopped reading the checker's main table, so `crc32c` and `call` were missing from completion.

The ops already have one list: `compiler/kir/src/rt_op/ops/*.ops`, which `build.rs` makes into `RtOp`.

## Decision

1. **The op lists are the catalog.** Under an op's line, indented lines name the built-ins it carries out, written as Kavach writes types:

   ```
   StrUpper,
       String.upper() -> String
   TextPadLeft,
       String.pad_left(Int, fill: Char = default) -> String
   FsReadText,
       fs.read_text(path: String) -> String ! FsError
   ```

   A receiver's letters (`[T]`, `{K: V}`, `Shared<T>`) are its type arguments; any other capital letter is a type the call settles. `= default` marks a parameter with a default; a method's are given by name. A standard library function is written with its module, and each of its parameters has a name. `X ! E` can fail with `E`; `nothing` is no value. A built-in lowered without an op of its own goes under `_,`.
2. **`build.rs` makes the table**, `kavach_kir::catalog`: each built-in's receiver, name, signature (as `Tpl`, a type with holes) and op, and `builtin(recv, name)` to find one. A line it can't read stops the build.
3. **Everyone reads it.** The checker makes a `Tpl` into its types for the receiver at hand (`checker/src/catalog.rs`), before the methods it types by hand; code completion lists the catalog's names. Lowering and the interpreter find a call's op with `catalog::op`, then carry it out by op, as the native runtime does: lowering adds the few operands the catalog doesn't spell out (a default `fill`, which `Char` check); the interpreter matches on the op, not the name.
4. **Families move one at a time.** A family's hand-written arms are deleted when it moves. Methods whose type needs a condition (`checked_pow` only on sized whole numbers, `join` only on lists of text) stay typed by hand.

Nothing behaves differently: the same signatures, ops and results.

## Consequences

- A new built-in method or standard library function is a line in the catalog, and its runtime: the native entry and the interpreter's arm for its op.
- The checker now depends on `kavach-kir` (which depends on nothing). Changing an op list rebuilds the checker; changing the checker still doesn't rebuild the runtime.
- A name can't be in one table and missing from another: a family in the catalog has one list of names.

## Alternatives considered

- **A file of its own for the catalog, beside the op lists.** A second format, and every op that carries out a built-in would be named in two files.
- **The interpreter's arms generated too.** They are code, not data; matching on the op gives the same single list of names.
- **Signatures parsed by the checker while it runs.** Mistakes would show only when a program used the method; reading them in `build.rs` stops the build instead.
