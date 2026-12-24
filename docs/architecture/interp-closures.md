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
function, a method; `let`, `while`, `for` and assignments. The rest
(strings with holes, `try`, `catch`, maps, lambdas made, `spawn`, …)
is the tree walk's.

Beyond the answers kept, a few reads are done where the value is, with
no copy made, when that can't change what happens: an operator on two
variables or literals that gives a plain number (`i * 4`, `a <= 0.0`), a
field or tuple part of a variable, an item of a list in a variable.

## Open questions

- Built-in methods (`xs.len()`, `x.max(y)`) are still found by name at
  each call (`builtin_method`). Finding them once per call site would
  need the built-in methods split by type first.
