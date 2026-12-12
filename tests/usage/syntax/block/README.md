# block

A block `{ … }` is an expression: its value is its last expression. Function bodies, `if` branches and `match` arms are blocks.

Spec: [1.9 Blocks are expressions](../../../../docs/spec/01-basics/09-blocks-are-expressions.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-area](basic-area.kav) | basic | positive | A block's value is its last expression, so a const can be worked out in steps. |
| [forms-branch-blocks](forms-branch-blocks.kav) | forms | positive | Each branch of an if is a block of several lines whose last expression is the branch's value. |
| [forms-function-body](forms-function-body.kav) | forms | positive | A function's body is a block: its last expression is the result, with no return. |
| [types.cases.toml](types.cases.toml) | types | positive, values.toml rows | a block whose value is each built-in type |
| [types-shapes.cases.toml](types-shapes.cases.toml) | types | positive, 8 rows | a list, a tuple, a record, a union, an optional, a lambda, an `if`, a `match` as its value |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 8 rows | in a block, four deep, in a loop, a lambda, a list literal, arithmetic; an inner name, an `if` inside |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | a block's value feeds `len`, `upper`, `map` and `sum`, `abs` |
| [places-argument](places-argument.kav) | places | positive | A block may be given straight to a function as an argument. |
| [places-match-arm](places-match-arm.kav) | places | positive | A match arm can be a block, and its last expression is the arm's value. |
| [mix-loop-in-block](mix-loop-in-block.kav) | mix | positive | A block holds a loop and a let, and gives the let's final value. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one expression, a literal last, a statement, Unicode, an empty list, a name made again after it |
| [misuse-name-used-after-block](misuse-name-used-after-block.kav) | misuse | negative | A name made inside a block ends with the block, so it can't be read after it. |
| [recipes-parcel-cost](recipes-parcel-cost.kav) | recipes | positive | A parcel's cost is worked out in steps inside a block, and only the cost is kept. |
| n/a | inputs | | a block takes nothing: it reads the names around it as any code does (1.4, 1.9) |
| n/a | fails | | a block adds no failure while running (1.9); a panic inside it is a panic as anywhere (5.6) |
| n/a | stages | | a block has the value of its last expression at every stage; the spec gives it no rule of its own that changes with the stage |
| [layout-indented-with-tabs](layout-indented-with-tabs.kav) | layout | positive | A program indented with tabs instead of spaces compiles and runs as the same program indented with spaces |
