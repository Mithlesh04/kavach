# continue

`continue` skips to the next round of the innermost loop; `continue name` goes on with the labeled loop.

Spec: [4.6 break and continue](../../../../docs/spec/04-control-flow.md#46-break-and-continue). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/04-control-flow](../../../conformance/04-control-flow/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-skip-blank](basic-skip-blank.kav) | basic | positive | continue skips the rest of the body and goes on with the next item. |
| [forms-in-while](forms-in-while.kav) | forms | positive | In a while loop, continue goes back to the condition; the count is changed before it. |
| [forms-labeled](forms-labeled.kav) | forms | positive | `continue name` goes on with the next round of the labeled outer loop. |
| [places-match-arm](places-match-arm.kav) | places | positive | A match arm inside a loop may be a continue, which skips to the next item. |
| [mix-enumerate](mix-enumerate.kav) | mix | positive | continue with enumerate skips the header row and keeps each other row's number. |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 12 rows | inside an if, an else, an else-if, an if in an if, a match arm and its block, an if-let, a catch handler with and without a name, an inner for, an inner while, a block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | every round, the first, the last, as the last statement, a loop with no rounds, a count with no end, `while true`, a label three loops out, Korean and Japanese words |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 2 rows | outside any loop, inside a lambda |
| [misuse-label-twice](misuse-label-twice.kav) | misuse | negative | Two loops, one inside the other, can't share a label. |
| [misuse-in-a-list-literal-for](misuse-in-a-list-literal-for.kav) | misuse | negative | `continue` can't skip a round of a list literal's `for`: put an `if` around the item instead. |
| [misuse-a-label-that-has-ended](misuse-a-label-that-has-ended.kav) | misuse | negative | the label of a loop that ended before |
| [recipes-skip-config-comments](recipes-skip-config-comments.kav) | recipes | positive | Reading settings lines, continue skips blank lines and lines that start with `#`. |
| [stages-continue-skips-the-zero-round](stages-continue-skips-the-zero-round.kav) | stages | positive | A for over known numbers whose body can continue is not checked while compiling, so dividing by the loop's number compiles, and the continue skips the 0 round while running. |
| n/a | layout | | made by the tool from the cases above; `continue` is one word, and no line break changes its meaning (1.1) |
| n/a | inputs | | `continue` takes no value, only a label, which [forms-labeled](forms-labeled.kav) and the edges row `three-loops-deep` pass (4.6) |
| n/a | types | | `continue` takes no value and gives none (4.6); the items a loop walks, of every type, are in [for's types](../for/README.md) |
| n/a | chain | | `continue` gives no value, so nothing follows it (4.6); a match arm that leaves gives the match no value (4.3) |
| n/a | fails | | `continue` can't fail while running: 4.6 gives it no failure, and a label that isn't around it is refused while compiling |
