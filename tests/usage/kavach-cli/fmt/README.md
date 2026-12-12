# kavach-cli/fmt

`kavach fmt [files or folders] [--check]`: the one layout of [12.7](../../../../docs/spec/12-maintainability.md#127-one-way-to-write-it), and which files it looks at ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md)). A layout case is written unformatted and runs only in the `fmt` stage (`Stages: fmt`); its `Fix:` is the exact text `kavach fmt` makes. A case with `Command:` checks which files are looked at, by the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-indent-body](basic-indent-body.kav) | basic | positive | kavach fmt indents a function's body by 4 spaces for its open {. |
| [edges-tabs-become-spaces](edges-tabs-become-spaces.kav) | edges | positive | Each tab of indentation becomes 4 spaces. |
| [forms-comment-line](forms-comment-line.kav) | forms | positive | A comment on a line of its own is indented like the code below it. |
| [forms-continue-after-operator](forms-continue-after-operator.kav) | forms | positive | A line that continues an expression ending in an operator gets one more level. |
| [forms-continue-inside-parens](forms-continue-inside-parens.kav) | forms | positive | Inside ( ... ) a line after an operator gets no extra level: the parenthesis already indents it. |
| [forms-continue-signature-clause](forms-continue-signature-clause.kav) | forms | positive | A signature clause such as require continues the fn line, so it gets one more level; the { on its own line doesn't. |
| [forms-continue-with-dot](forms-continue-with-dot.kav) | forms | positive | A line starting with . continues the one before, so it gets one more level. |
| [forms-nested-blocks](forms-nested-blocks.kav) | forms | positive | Each open { adds 4 spaces, so code two blocks deep gets 8 and three deep gets 12, whatever it had. |
| [forms-continue-two-lines](forms-continue-two-lines.kav) | forms | positive | Two lines in a row that each continue the line before get the same one more level, not one more each. |
| [forms-opened-on-one-line](forms-opened-on-one-line.kav) | forms | positive | Several brackets opened on one line count once: the items of total([ are one level deeper, not two. |
| [inputs-folder-only-kav-files](inputs-folder-only-kav-files.kav) | inputs | positive | kavach fmt --check with a folder looks only at its .kav files: a text file laid out any way doesn't count. |
| [inputs-only-given-files](inputs-only-given-files.kav) | inputs | positive | kavach fmt --check with one file checks only that file, so an unformatted file beside it doesn't count. |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | `--check` with nothing, a folder, files and `kv`; writing a project and a file |
| [edges-blank-lines](edges-blank-lines.kav) | edges | positive | kavach fmt keeps at most one blank line in a row, and none just inside { ... }. |
| [edges-text-over-lines](edges-text-over-lines.kav) | edges | positive | kavach fmt indents the line that opens a template over lines, but never changes the template's own lines. |
| [edges-trailing-spaces.cases.toml](edges-trailing-spaces.cases.toml) | edges | positive, 2 rows | one and four trailing spaces, on code lines and a blank line |
| [edges-syntax-error-left-unchanged](edges-syntax-error-left-unchanged.kav) | edges | failure | kavach fmt leaves a file with a syntax error unchanged, reports the error and ends with exit code 1. |
| [edges-empty-file](edges-empty-file.kav) | edges | positive | kavach fmt leaves an empty file empty: it adds no line break. |
| [edges-what-is-on-a-line-kept](edges-what-is-on-a-line-kept.kav) | edges | positive | kavach fmt sets only the layout of lines: the spacing written inside a line stays as it is. |
| [fails-check-not-formatted](fails-check-not-formatted.kav) | fails | failure | kavach fmt --check that finds a file not formatted lists it, changes nothing and ends with exit code 1. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | kavach fmt has one option, --check; an option it doesn't know is an error with exit code 2, and nothing is written. |
| [recipes-messy-program](recipes-messy-program.kav) | recipes | positive | A program pasted with mixed indentation and stray blank lines comes out of kavach fmt in the one layout. |
| [stages-names-kept](stages-names-kept.kav) | stages | positive | kavach fmt never renames: a name in the wrong style keeps its spelling, which kavach check refuses and kavach fix renames. |
| n/a | edges | | a file with no line break at its end: a `File:` always ends with one |
| n/a | misuse | | a path that is neither a `.kav` file nor a folder: an error, but the spec gives no exit code |
| [chain-then-check](chain-then-check.kav) | chain | positive | kavach fmt sets the layout, so kavach fmt --check after it finds every file formatted and ends with exit code 0. |
| n/a | layout | | every case here is about layout; each is filed by what it shows (`forms`, `edges`), and the tool's layout variants of them would only be formatted back |
| n/a | mix | | no setting changes the layout: there is one layout (12.7), and `kavach.toml` has no key for it (10.11) |
| n/a | types, nest, places | | a command line, not code: it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
