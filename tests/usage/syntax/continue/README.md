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
| [misuse-label-twice](misuse-label-twice.kav) | misuse | negative | Two loops, one inside the other, can't share a label. |
| [recipes-skip-config-comments](recipes-skip-config-comments.kav) | recipes | positive | Reading settings lines, continue skips blank lines and lines that start with `#`. |
| [stages-continue-skips-the-zero-round](stages-continue-skips-the-zero-round.kav) | stages | positive | A for over known numbers whose body can continue is not checked while compiling, so dividing by the loop's number compiles, and the continue skips the 0 round while running. |
