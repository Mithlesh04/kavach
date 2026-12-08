# block

A block `{ … }` is an expression: its value is its last expression. Function bodies, `if` branches and `match` arms are blocks.

Spec: [1.9 Blocks are expressions](../../../../docs/spec/01-basics/09-blocks-are-expressions.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-area](basic-area.kav) | basic | positive | A block's value is its last expression, so a const can be worked out in steps. |
| [forms-branch-blocks](forms-branch-blocks.kav) | forms | positive | Each branch of an if is a block of several lines whose last expression is the branch's value. |
| [forms-function-body](forms-function-body.kav) | forms | positive | A function's body is a block: its last expression is the result, with no return. |
| [places-argument](places-argument.kav) | places | positive | A block may be given straight to a function as an argument. |
| [places-match-arm](places-match-arm.kav) | places | positive | A match arm can be a block, and its last expression is the arm's value. |
| [mix-loop-in-block](mix-loop-in-block.kav) | mix | positive | A block holds a loop and a let, and gives the let's final value. |
| [misuse-name-used-after-block](misuse-name-used-after-block.kav) | misuse | negative | A name made inside a block ends with the block, so it can't be read after it. |
| [recipes-parcel-cost](recipes-parcel-cost.kav) | recipes | positive | A parcel's cost is worked out in steps inside a block, and only the cost is kept. |
| n/a | stages | | a block has the value of its last expression at every stage; the spec gives it no rule of its own that changes with the stage |
| [layout-indented-with-tabs](layout-indented-with-tabs.kav) | layout | positive | A program indented with tabs instead of spaces compiles and runs as the same program indented with spaces |
