# std-term

Usage cases for `std.term` ([spec 14.13](../../../docs/spec/14-standard-library/13-term.md)): colors and styles, progress bars and prompts. How the files are written: [format.md](../format.md).

Two facts shape every case here:

- **Output is not a terminal.** A case's output is captured, so every color and style function gives its text unchanged, and a progress bar prints nothing (14.13). The expected output is the plain text.
- **Standard input is what `Stdin:` gives.** A case without `Stdin:` reads an empty standard input, so every prompt meets the end of input at once and gives `none`, or `confirm`'s default. A case with `Stdin:` answers the prompts; what is read is not shown, so a question and what the program prints next share a line.

`std.term` needs `Console`, a default capability (8.1), so a one-file case can't leave it out: the capability mistake is the conformance test [term-needs-console](../../conformance/14-standard-library/term-needs-console/src/main.kav), which uses a `kavach.toml`.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.term.black` | [black/](black/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.red` | [red/](red/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.green` | [green/](green/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.yellow` | [yellow/](yellow/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.blue` | [blue/](blue/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.magenta` | [magenta/](magenta/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.cyan` | [cyan/](cyan/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.white` | [white/](white/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.gray` | [gray/](gray/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.bold` | [bold/](bold/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.dim` | [dim/](dim/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.italic` | [italic/](italic/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.underline` | [underline/](underline/README.md) | 14 (13 positive, 1 negative) | - |
| `std.term.style` | [style/](style/README.md) | 16 (14 positive, 2 negative) | - |
| `std.term.progress` | [progress/](progress/README.md) | 11 (9 positive, 2 negative) | - |
| `std.term.Progress.step` | [progress-step/](progress-step/README.md) | 20 (16 positive, 1 failure, 3 negative) | - |
| `std.term.Progress.done` | [progress-done/](progress-done/README.md) | 11 (9 positive, 2 negative) | edges: `done` twice on one bar (spec silent) |
| `std.term.prompt` | [prompt/](prompt/README.md) | 11 (10 positive, 1 negative) | - |
| `std.term.prompt_int` | [prompt-int/](prompt-int/README.md) | 8 (7 positive, 1 negative) | edges: an answer that isn't a whole number (spec silent on the line end) |
| `std.term.prompt_float` | [prompt-float/](prompt-float/README.md) | 8 (7 positive, 1 negative) | edges: an answer that isn't a number (spec silent on the line end) |
| `std.term.prompt_secret` | [prompt-secret/](prompt-secret/README.md) | 7 (6 positive, 1 negative) | - |
| `std.term.confirm` | [confirm/](confirm/README.md) | 6 (5 positive, 1 negative) | edges: answers in capitals or with spaces (spec silent) |
| `std.term.choose` | [choose/](choose/README.md) | 2 (2 negative) | every positive case: the layout of the options is not in the spec |
| `stages`: the 13 styles and `style` | [stages-plain-under-test.cases.toml](stages-plain-under-test.cases.toml) | 14 (14 positive) | - |
| `stages`: 4 prompts | [stages-no-answer-under-test.cases.toml](stages-no-answer-under-test.cases.toml) | 4 (4 positive) | `prompt_secret`, `choose` (needs-spec) |
| `mix`: the 13 styles and `style` | [mix-styles.matrix.toml](mix-styles.matrix.toml) | 182 (182 positive) | - |
