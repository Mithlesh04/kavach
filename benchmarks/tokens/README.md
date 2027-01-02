# Tokens an AI spends on everyday steps

How many tokens a step costs with plain file tools, and with Kavach's own commands (spec [13.10](../../docs/spec/13-ai-tooling/10-measuring.md)). One script, [measure.py](measure.py), does each step for functions picked at random from a real project, and counts what the AI writes and what it gets back.

```
python benchmarks/tokens/measure.py <kavach> <copy of a project> 40
```

It changes the project and puts it back with Git, so give it a copy. It needs the Python package `tiktoken`.

## What each side does

The plain side is a careful AI, not a wasteful one: it searches for the exact name and reads a window of 60 lines, never a whole file where a part will do.

| Step | Plain tools | Kavach |
|---|---|---|
| Read a function | `grep` for its declaration, then 60 numbered lines from there | `kv read orders.total` |
| Who uses it | `grep` for the word in the whole project | `kv callers orders.total` |
| Rename it | That `grep`, then an edit of each line it found | `kv rename orders.total sum_up` |
| Read it, change one line | The same read, then an edit with the old and the new line | `kv read orders.total`, then `kv edit before orders:12-18#c86b/13` |
| Find one line of it, change it | The same as above | `kv read orders.total --find rate`, then `kv edit text orders.total '<the line>' '<the new ones>'` |
| See what a module has | The whole file, numbered | `kv outline src/orders.kav --short` |
| Test it | `kavach test`, the whole project | `kv t orders.total` |

## Results

2027-01-02, the version after 1.3.0, tokens of `o200k_base`, 40 functions each. The mean for one step:

**kavach-sql** (two packages, about 4,000 lines)

| Step | Plain tools | Kavach | Saved |
|---|---|---|---|
| Read a function | 638 | 146 | 77% |
| Who uses it | 398 | 76 | 81% |
| Test it | 6,993 | 36 | 99% |
| Rename it | 1,176 | 30 | 97% |
| Read it, change one line | 703 | 255 | 64% |
| Find one line of it, change it | 753 | 90 | 88% |
| See what a module has | 2,428 | 428 | 82% |

**kavach-postgres** (one package)

| Step | Plain tools | Kavach | Saved |
|---|---|---|---|
| Read a function | 767 | 288 | 62% |
| Who uses it | 415 | 91 | 78% |
| Rename it | 1,257 | 26 | 98% |
| Read it, change one line | 885 | 389 | 56% |
| Find one line of it, change it | 681 | 97 | 86% |
| See what a module has | 2,983 | 301 | 90% |

- **The goal of 90% is met** for renaming, for testing one function, and for listing a module in one of the two projects.
- **It isn't met for listing uses (about 80%), reading a function (62% to 77%), or changing one line of it (56% to 64%).** Most of what is left is the code itself: an AI that must see a function pays for it. One that looks for a line and changes it by its text saves 86% to 88%, and the change alone, of a text it has seen, costs about 20 tokens.
- **The numbers leave out what goes wrong.** The word search also finds other things of the same name, and a line an AI edits by hand may break a use it didn't see. `callers` and `rename` know what each name means.
- **The one-letter forms (`kv r`, `kv u`) cost as much as the words (`kv read`, `kv callers`)** with this tokenizer: both are one token. `kv` in place of `kavach` saves two each time, and `x`, `t`, `c` and `v` save `--short`.

Another tokenizer, such as Claude's, gives other numbers; the shares should be close.

## That the answers are right

Savings are worth nothing if an answer is wrong. Each kind of step is checked on generated cases, run on 2027-01-01:

| What | Cases | Wrong | Test |
|---|---|---|---|
| Edits by name, by lines and by one of the lines read | 81,538 | 0 | `tools/ai/tests/edit.rs`, `KAVACH_EVERY=1` |
| Texts changed by `edit text` (18,478), or refused as they are there more than once (4,964) | 23,442 | 0 | `tools/ai/tests/swap.rs`, `KAVACH_EVERY=1`, 2027-01-02 |
| Moves of modules, folders and declarations; the program must print the same after each | 30,000: about 20,000 made, the rest refused with a reason that holds | 0 | `tools/cli/tests/moves.rs`, `KAVACH_MOVES=30000` |
| Renames, in the same way | 30,000: about 26,000 made | 0 | The same |
| Uses found, compared with what the compiler knows | 12,867 | 0 | `tools/ai/tests/find.rs`, `KAVACH_EVERY=1` |
