# kavach-cli/fix

`kavach fix [files or folders]`: every safe fix of [12.7](../../../../docs/spec/12-maintainability.md#127-one-way-to-write-it), a tag checker's fix for its literal ([10.15](../../../../docs/spec/10-modules-and-packages/15-tagged-literals.md)), deprecations ([12.6](../../../../docs/spec/12-maintainability.md#126-deprecation-with-automatic-migration)), names in the wrong style ([1.5](../../../../docs/spec/01-basics/05-names.md)) and what is gone from Kavach. A case shows the code before; its `Fix:` is the code `kavach fix` writes, in the `fix` stage (`Stages: check, fix`). Where `kavach fix` must leave the code, `Fix:` is the code unchanged. Their lines carry 13.6's codes.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-const-made-let](basic-const-made-let.kav) | basic | negative | kavach fix makes a const that the code changes a let, a safe fix. |
| [basic-a-crash-by-option](basic-a-crash-by-option.kav) | basic | positive | kavach fix file:line --option 2 writes the second way to fix the crash on that line into the file, here a require on the function. |
| [forms-arm-that-never-matches](forms-arm-that-never-matches.kav) | forms | warning | kavach fix takes out a match arm that comes after the catch-all and so can never match. |
| [forms-assign-in-condition](forms-assign-in-condition.kav) | forms | negative | kavach fix makes = in an if condition ==. |
| [forms-deprecated-call](forms-deprecated-call.kav) | forms | warning | kavach fix rewrites a call to a deprecated function with its fix expression. |
| [forms-else-if-never-true](forms-else-if-never-true.kav) | forms | warning | kavach fix takes out an else if that an earlier condition already covers. |
| [forms-gone-int-parse](forms-gone-int-parse.kav) | forms | negative | kavach fix writes Int.parse(s), which is gone, as the conversion Int(s). |
| [forms-gone-math-mean](forms-gone-math-mean.kav) | forms | negative | kavach fix writes math.mean(xs), which is gone, as the list method xs.mean(x => x). |
| [forms-gone-term-ask](forms-gone-term-ask.kav) | forms | negative | kavach fix writes term.ask, the old name, as term.prompt. |
| [forms-gone-triple-quotes](forms-gone-triple-quotes.kav) | forms | positive | kavach fix writes text in """, which is gone, in backticks, with \ and { escaped, so it is the same text. |
| [forms-gone-var](forms-gone-var.kav) | forms | negative | kavach fix writes var, which isn't Kavach, as let. |
| [forms-name-style](forms-name-style.kav) | forms | negative | kavach fix renames a variable in the wrong style to snake_case, with every use. |
| [forms-odd-test](forms-odd-test.kav) | forms | warning | kavach fix makes x % 2 == 1 on a signed number x % 2 != 0, which negative odd numbers pass too. |
| [forms-range-one-past-the-end](forms-range-one-past-the-end.kav) | forms | warning | kavach fix makes a loop over 0..=xs.len() that reads xs[i] a loop over 0..xs.len(). |
| [forms-slice-methods.cases.toml](forms-slice-methods.cases.toml) | forms | negative, 5 rows | `slice`, `take`, `skip`, `reverse` and `truncate` made slices |
| [forms-tag-checker-fix-from-a-package](forms-tag-checker-fix-from-a-package.kav) | forms | positive | kavach fix applies the fix a dependency's tag checker gives for its literal, here select for a misspelled selct, and ends with exit code 0. |
| [forms-tag-fix-in-a-template](forms-tag-fix-in-a-template.kav) | forms | negative | kavach fix applies a tag checker's fix; in a tagged template a quote may be written, and a tag without param reads the braces as text. |
| [forms-type-name-style](forms-type-name-style.kav) | forms | negative | kavach fix renames a type in the wrong style to PascalCase, where it is declared and where it is used. |
| [forms-uses-added](forms-uses-added.kav) | forms | negative | kavach fix adds the uses a pub function needs: Fs.write, for a function that writes a file. |
| [forms-a-crash-with-no-option](forms-a-crash-with-no-option.kav) | forms | positive | kavach fix file:line with no --option shows the ways to fix the crash and changes nothing. |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the project, a folder, a file and `kv fix` |
| [edges-closest-name-not-applied](edges-closest-name-not-applied.kav) | edges | negative | A misspelled name's closest match may not be the one meant, so kavach fix leaves it, and the error stays. |
| [edges-deprecated-argument-in-parentheses](edges-deprecated-argument-in-parentheses.kav) | edges | warning | Where the fix expression uses a parameter inside an operator, an argument that is an expression goes in parentheses, so it keeps its meaning. |
| [edges-deprecated-default-argument](edges-deprecated-default-argument.kav) | edges | warning | A parameter the call leaves out stands for its default in the fix expression, so the rewritten call names the default. |
| [edges-deprecated-replacement-not-imported](edges-deprecated-replacement-not-imported.kav) | edges | warning | A rewrite that wouldn't compile where the call is, as its replacement isn't imported there, isn't made: the call keeps its warning. |
| [edges-deprecated-through-module](edges-deprecated-through-module.kav) | edges | warning | A deprecated call made through its module keeps the module on the replacement from that module. |
| [edges-tag-fix-with-a-quote-left](edges-tag-fix-with-a-quote-left.kav) | edges | negative | A tag checker's fix that holds a quote can't be written in a literal in quotes, so the problem is shown without it, and kavach fix leaves the literal. |
| [edges-unused-use-removed](edges-unused-use-removed.kav) | edges | negative | When a fix takes away the last use of a module, kavach fix removes its use line too. |
| [edges-endless-while-left](edges-endless-while-left.kav) | edges | warning | A while loop that never ends has no one right fix, so kavach fix leaves it and its warning. |
| [edges-pub-name-not-renamed](edges-pub-name-not-renamed.kav) | edges | negative | kavach fix leaves a pub name in the wrong style alone, as other files may use it; the error stays. |
| [edges-taken-name-not-renamed](edges-taken-name-not-renamed.kav) | edges | negative | kavach fix leaves a wrongly styled name whose fixed spelling is already taken; the error stays. |
| [edges-triple-quotes-on-one-line-left](edges-triple-quotes-on-one-line-left.kav) | edges | positive | Text in """ that starts on the line of its quotes and goes on to the next has no backtick form that reads the same, so kavach fix leaves it. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | kavach fix has no --all: it applies every safe fix without being asked, and an option it doesn't take ends with exit code 2. |
| [recipes-old-program-moved](recipes-old-program-moved.kav) | recipes | negative | A program written for an older Kavach, with Int.parse, a slice method and a changed const, moves to today's Kavach with one kavach fix. |
| n/a | forms | | `--edition`: it waits for a second edition (10.8) |
| n/a | forms | | an overflow's first help, `Int(a) + Int(b)` (1.8): which ones leave no error is for the compiler to work out |
| n/a | edges | | what `kavach fix` prints for each fix: only the summary line's form is given |
| [mix-workspace-members](mix-workspace-members.kav) | mix | positive | kavach fix at a workspace's root fixes the .kav files of each member too, here var written as let. |
| [check: chain-after-fix](../check/chain-after-fix.kav) | chain | positive | `kavach fix`, then `kavach check` finds no error |
| [test: chain-after-fix](../test/chain-after-fix.kav) | chain | positive | `kavach fix`, then `kavach test` passes |
| [fails-an-option-that-needs-a-decision](fails-an-option-that-needs-a-decision.kav) | fails | failure | Returning an error needs its type chosen, so kavach fix leaves that option to the developer: nothing changes, with exit code 1. |
| n/a | stages | | the cases here are its stages cases: each is refused at the `check` stage and becomes its `Fix:` at the `fix` stage (format.md) |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
