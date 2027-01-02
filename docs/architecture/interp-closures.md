# Function bodies compiled to closures

How `kavach run`, the tree-walking interpreter (`compiler/interp`), runs a
function's body as a tree of Rust closures made once, instead of walking
the syntax tree each time. Status: built (1.1); kinds of
expression not compiled yet still walk the tree.

## Why

Each step of the tree walk asks the same questions again: what a name
stands for (a hash lookup by where it is), whether anything is noted at
the expression, which method a call reaches, what type a literal has.
The answers never change while the program runs. Roop's frame spent most
of its time asking them: `eval`, `eval_kind` and the lookups inside them
were a quarter of its instructions.

A closure made once for each expression asks them once, when it is made,
and keeps the answers: the variable's definition, the field's name, the
function a call reaches, the literal's value.

## Where code is made and kept

- A function's body is compiled the first time the function is called
  (`call_frames.rs` → `compiled/mod.rs`), the whole body at once.
- The code is kept in `Tables`, by the body's address. `Tables` belongs
  to one program (one generation, when running hot), and every task of
  the program shares it, as it shares the float literals already read.
- A program running with `--hot` doesn't use compiled code: its functions
  are swapped while it runs.

## Falling back to the tree walk

Every expression, statement and block can be compiled: one the compiler
doesn't know yet becomes a closure that calls the tree walk for it
(`eval`, `stmt`, `block`). So code is always complete, and each new kind
compiled is one small change, checked by the whole test suite.

An expression is compiled only when the tree walk would take its plain
path:

- Nothing is noted at it (`Tables::noted`): no limit, `String<max: n>`,
  inline union member, worked-out constant or `Json` literal. Those fall
  back.
- At run time, a compiled expression first checks the parts held for a
  spawned call (`held`, spec 9.1): while any are held, it falls back.
- A call the tree walk answers without calling (`Tables::special`), a
  GPU call, a sum per key, an `inout` argument whose keys call
  something (`xs[pick()]`), a call of a generic function: each falls
  back. So does a call whose receiver was worked out already
  (`held_receiver`, `c[k] += a` on a program's own type).

## What stays the same

The closures call the same functions the tree walk calls, with the same
spans, in the same order. So these keep working unchanged:

- **Errors, panics and line numbers**: a panic carries the span of the
  same expression; the crash report's functions (`panic_trail`) are
  noted by the same call functions.
- **`inout`** (spec 3.9): a call lends its `inout` arguments
  (`lend_inout`) and writes them back (`write_back`) as the tree walk
  does; one whose keys call something falls back.
- **Lambdas** keep what they capture as before: making one is the tree
  walk's `closure`.
- **Tasks and the baton** (decision 0146): code holds only the syntax
  tree, definitions and plain values made once. A thread runs it only
  while its task holds the turn, as it reads the tables.
- **Drops** (spec 6.1): blocks push and end their variables, and run the
  waiting `drop`s before and after each statement, exactly as
  `statements` does.
- **Secrets and debug views**: values are the same values, so hiding a
  secret and printing for `debug` don't change.
- **Deep recursion** (spec 3.8): the stack check is the same; each
  closure keeps its frame small, as the tree walk's functions do.

## What is compiled

Names, literals, operators and chains of comparisons, `if`, `match`,
`if let`, blocks, `return`, field reads, items read by index, tuples
and their parts, lists, `-x` and `not x`; calls of a program's function,
a built-in function, a record or variant made, a standard module's
function, a method (a built-in one found once, below); `let`, `while`,
`for` and assignments; text with values in it, maps, `try`, `catch` and
`with { … }`. The rest (lambdas made, `fail`, `spawn`, …) is the tree
walk's.

Beyond the answers kept, a few reads are done where the value is, with
no copy made, when that can't change what happens: an operator on two
variables or literals that gives a plain number (`i * 4`, `a <= 0.0`), a
field or tuple part of a variable, an item of a list in a variable.

## Built-in methods found once

A built-in method used to be found by name at each call: a program's own
methods first, then a chain of checks (`method_plain`,
`builtin_method`), then the catalog's match on the type's name and the
method's (decision 0168), then the number methods by name. Its answer
depends only on the receiver's kind, so a call site now keeps it for the
last kind it saw (`compiled/found.rs`):

- the catalog's op, for text, lists, dicts, sets, chars and numbers: the
  call goes straight to `catalog_call`;
- a number's method (`abs`, `min`, `max`, `clamp`, `div_floor`, …),
  named once as a `Named` (`named_numbers.rs`): straight to
  `number_named`. `min`, `max` and `clamp` of `Float`s and integers are
  worked out with no copies, ordered as `ops::compare` orders them
  (`-0.0` and `0.0` equal, `NaN` in, `NaN` out);
- else found by name, as before.

A kind is the value's kind and its type's name, which a program's own
methods are added under (`Int32` apart from `Int`). Nothing is kept for
a method that something before the built-ins takes for some values:
`unwrap` and the other optionals' methods, `map` and `text` (arguments
arranged by name), `to_list`, `wait`, `update`, or a method a program
adds to the type. `math.sqrt(x)` and the other functions of `Float`s
are found once too, as a function (`std_math::float_fn_of`).

## Copies, drops and lists made

- `let (x, y) = v` moves a tuple's items into the names, and leaves the
  tuple's list for the next tuple made (one not much longer than it).
- `x op= v` on a number variable, and `xs[i] = v`, `xs[i] op= v` on a
  list in a variable, are compiled (`compiled/assigns.rs`): the key by
  its code, the rest as `assign_with` does it (`assign_op`). A number
  changed by a number is stored where it is.
- `match` arms of names, `_` and variants with patterns for their fields
  are compiled (`compiled/patterns.rs`): the value is tested with
  nothing copied, then bound as `match_into` binds it.
- `+`, `-`, `*` and the comparisons each get a closure of their own,
  so the check of which operator it is folds away.
- Numbers and `Bool`s are copied and let go of with no call
  (`Value::copied`, `Value::let_go`), and a value with no limit to keep
  skips the limits' lookup (`limited`).
- `ExactSum::rounded` (`xs.sum(f)` of floats) checks the bits below its
  rounding point a piece at a time, not a bit at a time, with no list
  made: the same bits, checked against the old way in its tests.

## Numbers

Callgrind instructions for one Roop frame run (`kavach run`, a 480×300
frame drawn on the CPU, about 3.9G of it checking the program), and wall
time of the whole run, best of 5, both binaries on cores 40–43 taking
turns:

| Step | Roop frame run | Wall |
|---|---|---|
| Before (03937011c3) | 25.15G | 13.8 s |
| Built-ins found once, `ExactSum` | 23.02G | |
| `min`/`max`/`clamp` with no copies, tuple `let` | 21.58G | |
| Assignments compiled, limits skipped | 20.30G | |
| Copies and drops with no call | 20.04G | |
| `match` patterns compiled | 19.92G | |
| A closure for each common operator | 19.45G | 10.2 s |

The frame alone, past checking the program: 21.25G → 15.55G (1.37×).
The other interpreter benchmarks (`benchmarks/`, scaled as the last step
measured them): `fib` 296 → 237 ms, `records` 1304 → 1047 ms, `mixed`
1657 → 1471 ms.

## Open questions

- What is left is flat: operators on two values (`quick` and the
  closures around it, about 9%), calls and their arguments, copies and
  drops of values (about 5%), and allocation (about 5%), much of it
  tuples, each a list of its own. A tuple held without a list, or
  numbers kept unboxed in a frame's slots, would need a change to
  `Value` that every part of the interpreter sees.
