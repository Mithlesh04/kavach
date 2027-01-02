# 13.13 Places: read and change any part

Decided in [decision 0333](../../decisions/0333-places-for-ai-tools.md). A **place** names a part of a program, the same way in every command:

| Place | Means |
|---|---|
| `orders.total_paid`, `Order.amount` | A declaration, named as in 13.5, with its doc comment |
| `orders.total_paid/doc`, `/sig`, `/body` | Its doc comment, its signature with contracts and examples, or its body |
| `orders.total_paid/uses`, `/require`, `/ensure`, `/example` | Its clauses of that kind, all of them, or one as `/require2` |
| `Order/invariant`, `Seller/can`, `/model`, `/settings`, `/limit`, `/approve` | A type's invariants, or those parts of an agent |
| `orders/use` | The `use` lines of a file |
| `Seller.order`, `Seller.agent.paused` | An agent's handler |
| `orders:41`, `orders:40-80` | Lines of a module, from 1, both ends included |
| `src/orders.kav:40-80` | The same, by the file's path from the current folder |
| `orders`, `src/orders.kav`, `src/shop` | A whole file, or a folder with everything in it |

A name that fits several places is an error that lists them. So is a line past the file's end, which says how many lines there are.

- **A name may be as short as it is clear,** as in 13.5. A whole name wins over the end of another: `orders.total` is that one, also when there is a `shop.orders.total`. A name that is a file's and a declaration's is an error too: write the file's path, or the declaration with its module. A parameter is named with its function: `total_paid.orders`. In a workspace, a name of the package you are in wins over another package's.
- **A field, a variant or a parameter** is its whole lines, with its doc comment.
- **`/body`** has its braces. A type's is its fields and methods.
- **A test file** is `orders.test`. Outside a project, a file's module is its name.

**`kavach read <place>…`** (`kv r`) prints each place under a line with its module, its lines and a **mark**:

```
kavach read orders.total_paid cart:3
```

```
orders:12-14#a3f1
/// Sum of all paid orders.
pub fn total_paid(orders: [Order]) -> Decimal {
    orders.filter(.is_paid()).sum(.amount)
}
cart:3#07be
const limit = 10
```

**Markdown and TOML files** have places too: the headings of one, the tables of the other. `kavach outline README.md` lists them with their lines, and a part of a title, whatever its case, is enough to read one with all under it:

```
kavach outline README.md
1-40 # Shop
12-20 ## Install
kavach read README.md/install kavach.toml/dependencies
```

**`kavach read <place>… --find <text or pattern>`** prints only the lines of each place that have the text, or that the pattern fits, as `kavach find` takes them (13.2), with their numbers. The mark above them is the whole place's, so any of its lines may be changed with it:

```
kavach read orders.total_paid --find sum
orders:12-14#a3f1
13:     orders.filter(.is_paid()).sum(.amount)
```

They, and other files that aren't `.kav`, are read and counted but not edited: an AI's own tools do that, and git's commands are short already.

Of a `.env` file only the names are shown, `API_KEY=…`, as its values may be secret.

A place that starts or ends inside a line has no mark: those lines hold more than was shown.

**`kavach count <place>…`** (`kv n`) prints lines of code, of comments and blank, one row for each place. A folder gives a row for each file and one for the whole, and with no place it is the folder you are in. A line with code and a comment is code.

`--kinds` counts what is declared instead: a summary of a file or a folder, for a few tokens. Kinds it has none of are left out, and `uses` lists the capabilities its functions use:

```
kavach count src/shop.kav --kinds
shop: 4 fns, 1 method, 2 types, 5 fields, 1 test, 3 examples, 2 require, 1 module used, 3 pub, uses Console Net
```

**`kavach edit replace|before|after|delete <place>`** (`kv e`) changes a place. The new code is on standard input; `delete` takes none.

- **A place by lines needs its mark,** `orders:40-80#a3f1`: four digits made from the lines' text. When the lines have changed since they were read, nothing is written, and the answer shows them as they are now. A place by name needs none. Some of the lines that were read are named after the mark, with no other read: `orders:40-80#a3f1/52-54`. Code for lines goes in as it is given; code for a declaration gets its indent.
- **`replace` of a file that isn't there** makes it, with its folders.
- **`replace` of a declaration** follows 13.5: its doc comment stays, unless the new code has one, and the new code declares the same name. A field, a variant or a parameter with other code on its line is changed through what holds it, or through its lines.
- **A clause** is added, replaced or deleted by its kind: `kavach edit after orders.total_paid/require` with `require rate > 0`. When there is none yet, it goes where its kind is written, so nobody has to look where that is.
- **The top and the bottom:** `before` and `after` a file put code at its start and its end; `before` and `after` a `/body`, first and last inside its braces.
- **`before` and `after`** put the code on lines of its own, with a blank line where declarations need one. A comment put before a declaration goes right above it.
- **It is checked as in 13.5:** a change that adds an error to the program isn't saved. Mending a syntax error may uncover others that it hid: they don't stop the change, and the answer says how many errors are left.
- **`kavach edit text <place> <old> <new>`** changes a part of a line, or of several, in a place: `kavach edit text orders.total_paid ".amount" ".paid"`. It needs no mark and no reading before it, as the old text says what was there. That text must be in the place exactly once, its case and spaces too: when it isn't, nothing is changed, and the answer lists the lines that have it. It is never found inside a longer name or number: `n = 1` isn't in `n = 10` or `n = 1.5`. An empty new text takes the old one out, and a line that is then blank goes with it. To rename, use `kavach rename`, which finds every use.
- **The answer is one line** with the new place and mark: `saved orders:40-83#91bc`.
- **Several changes in one call:** `kavach edit -` reads them from standard input, each after a line `>>> replace orders.total_paid`. The last line is `>>> end`: without it the input may be cut off, and nothing is saved. Lines are counted as they were before the call. All are saved, or none.

**`kavach move <from> <to>`** (`kv mv`) moves or renames a file or a folder, or moves a declaration to another module. The program does the same afterwards:

```
kavach move shop.cart store.basket         # a module, by its name or its path
kavach move src/shop src/store             # a folder with all in it
kavach move prices.of shop.cart            # a declaration, into the module shop.cart
```

- **What is there is a path,** and so is a name with `/` or `.kav`; any other name is a module's, with dots. A module's name wins over a declaration's. Into a folder that exists, a file goes under its own name, as `mv` does.
- **What follows:** every `use` and every name written through the module, in the whole workspace; the module's tests beside it and its found cases (11.4); the path of an `embed` (10.16); and in `kavach.toml` the `[architecture]` rules, `[limits.files]`, `[log.levels]` and the files it names. A `use` keeps the name the file wrote with `as` when the new one is taken there.
- **A declaration** goes with its doc comment, and with the `use`s its code needs, at the end of the module; a `const` goes above the other declarations, as they may need it. A module that isn't there is made. What another module now uses becomes `pub`, and the answer says so.
- **It is refused,** and nothing is changed, when a name would mean something else afterwards, when something is there already, or when the program has errors. Left where they are: the file the program or library starts at, the source and tests folders, `kavach.toml`, hidden files, a folder with a package in it, and anything that would go to another package.

**`kavach delete <file, folder or declaration>`** (`kv rm`) is refused while something outside it uses it, and lists those uses. A module's tests and found cases go with it. It works in a program with errors too, unless a file that stays has a syntax error, which may hide a use.

These rules hold for every command that writes:

- Only files in the project's folder are changed, never through a link that leads out of it, and never those of a dependency.
- Several files are saved together or not at all, also when the command is killed while it saves them: what they held is written to `.kavach/undo.json` first, and the next `kavach` command in the project puts it back and says so. A file that somebody changed since keeps that change. No file is ever half written.
- Commands that save take turns. A file that changed while the change was checked is not overwritten: the command says to read it again.
- `--dry-run` shows the change and saves nothing: for `rename`, `add-field` and `add-param`, each new line under its file, the first 50.

**Code with errors, or outside its project,** is still answered by `read`, `count`, `outline` and `query find`, from its syntax alone; a last line says so. `query callers` and `move` need every name's meaning, so they show the errors instead. When the file or folder given to `callers` has code that is in no program of the workspace, such as a loose sample that uses one of its packages, the lines there with the same word are listed apart, as it may be another one. A file of `tests/` with a `main` is such a sample too, as a story has none (11.8): its errors don't stop a command, `callers` lists its lines apart also when no folder is given, and `rename` leaves it as it is and says so.

`kavach mcp` offers these commands through one tool (13.8).
