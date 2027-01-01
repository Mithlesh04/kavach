# 0333. One way to name a place, for reading and changing code with few tokens

- **Status:** Accepted (a maintainer, 2027-01-01)
- **Date:** 2027-01-01
- **Changes:** spec [13.2 to 13.5 and 13.8](../spec/13-ai-tooling/README.md)

## Context

A maintainer asked (2027-01-01) that AI tools find, read, write, count and move any part of a program with few tokens, right at least 99.99% of the time. Today `kavach edit` changes whole declarations only, nothing reads one line or one comment, `query` can't find a field's uses, and a file that doesn't compile gets no answer. An assistant then falls back on text search and whole files.

## Decision

**A place** names any part of a program, the same in every command:

| Place | Means |
|---|---|
| `orders.total_paid`, `Order.amount` | A declaration, its doc comment included |
| `orders.total_paid/doc`, `/sig`, `/body` | Only its doc comment, signature or body |
| `orders:41`, `orders:40-80` | Lines of a module |
| `src/orders.kav:40-80` | The same, by the file's path |
| `orders`, `src/shop` | A whole file, or a folder |

**The commands**, each with a short form:

| Command | Short | Does |
|---|---|---|
| `kavach read <place>…` | `kv r` | Prints the places' lines, each part under one line with where it is |
| `kavach query find <text>` | `kv f` | Declarations, variables and tests by name, with first and last line; `--comments` looks in comments |
| `kavach query callers <name>` | `kv u` | Every use, now of fields and named arguments too |
| `kavach count <place>…` | `kv n` | Lines of code, comments and blanks |
| `kavach edit replace`, `before`, `after`, `delete <place>` | `kv e` | Changes a place; the new code is on standard input |
| `kavach move <from> <to>` | `kv mv` | Moves or renames a file, a folder or a declaration, with every use |
| `kavach delete <file or folder>` | `kv rm` | Refused while something uses it |

Creating a file is `edit replace` of a path that isn't there yet. `rename` stays as it is.

**Lines carry a mark.** `read` prints a short mark of the lines' text, `orders:40-80#a3f1`, and an edit by lines must give it back. When the lines have changed since, nothing is written and the answer shows them as they are now. A change by name needs no mark.

**Several changes at once** go in one call, `kavach edit -`, saved all together or not at all.

**Answers are short.** A change that is saved answers with one line: `saved orders:40-83#91bc`. Long lists stop at 50 hits and say how many are left.

**Unchecked code is still answered.** Where names can't be resolved, `read`, `outline`, `count` and `find` work from the syntax and say so. `query callers`, `move` and `delete` need the compiler, so they refuse instead of guessing.

**Only the project's folder** can be changed, never through a link that leads out of it. `--dry-run` shows a change without saving it.

`kavach mcp` offers the same through one tool that takes a short command, so its description is read once, not once for each command.

## How it is measured

- **Correct:** at least 30,000 generated cases for each kind of operation, over the standard library, tests, examples and package repositories, compared with what the compiler knows. None may be wrong.
- **Tokens:** the same tasks done with text search and whole files, and with these commands. A command or short form that saves nothing is left out.

## Consequences

- More commands to learn, so the guide in `llms.txt` must stay small.
- A name such as `orders` can be a module and a declaration. The command then lists both and changes nothing.

## Alternatives considered

- **Line numbers without a mark:** a little shorter, but an edit after another change hits the wrong lines, silently.
- **Patches (diffs):** they repeat the old lines, which is what `edit` is there to save.
- **JSON for every answer:** easier for programs, but more tokens. `--format json` stays an option.
