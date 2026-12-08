# 10.15 Tagged literals

A package can give text a meaning the compiler checks: a **tagged literal**. `sql"select id from orders where owner = $1"` is a `Query`, and the package's checker reads the text when the program is compiled, so a misspelled keyword is a compile error at its column, not a failure in production ([decision 0100](../../decisions/0100-tagged-literals.md)).

```kavach
// In package pg:
pub(out) type Query {
    text: String                // not pub: only the literal and pg itself make a Query
    params: [Json] = []         // the values of its `{…}`, in order
}

/// SQL for PostgreSQL, checked when the program is compiled.
pub(out) literal sql: Query check check_sql param pg_param language "sql"

fn check_sql(text: String) -> [LiteralProblem] { … }

/// How PostgreSQL writes the n-th parameter: `$1`, `$2`, ….
fn pg_param(n: Int) -> String {
    `${n}`
}

// In a program:
use pg.{sql}

const recent = sql"select id, item from orders where owner = $1"
const mine = sql`select id, item from orders where owner = {owner}`
// mine.text is "select id, item from orders where owner = $1"; mine.params holds owner
const bad = sql"selct id from orders"      // compile error at `selct`, from check_sql
```

- **Declaring a tag.** `literal name: T check f` declares the tag `name`. `T` is a record whose first field is a `String`: the literal's value is a `T` holding its text, its other fields taking their defaults. `f` takes the text and gives `[LiteralProblem]`. It must be pure, with no `uses` (8.1), as it runs while the program is compiled. `param p` is optional: the tag then takes parameters (below). `schema "db/schema.sql"` or `schema? "db/schema.sql"` is optional: the checker then gets that file's text too (below). `language "sql"` is optional: it tells editors which language to colour inside the literal (**Colours in editors**, below).
- **Writing one.** The tag's name is written right before the quote or backtick, with no space: `sql"…"`, `` sql`…` ``, or `pg.sql"…"` through the package. A literal over lines is a tagged template, as all text over lines is written in backticks (1.7): `sql"""…"""` is a compile error that shows `` sql`…` ``.
- **Text in quotes is raw.** Inside `sql"…"`, `\` and `{` are characters like any other: no escapes and no interpolation, and `at` counts characters of the text as written. Values go in separately, as `$1` does in SQL.
- **A tagged template.** `` sql`…` `` is a template (1.7, [decision 0131](../../decisions/0131-plain-strings-and-backtick-templates.md)): escapes are read (`\n`, `\{` for a brace, `` \` `` for a backtick), and it spans lines as a template does, when its text starts on the line after the backtick. Under a tag with `param`, each `{…}` in it is a **parameter**: its value is never pasted into the text, so a value can't change what the text means ([decision 0142](../../decisions/0142-tagged-template-parameters.md)). Under a tag without `param`, braces are text (below).
- **Placeholders.** `param p` names the function that writes the n-th parameter in the text, counting from 1: `p` must be `fn p(n: Int) -> String`, pure, with no `!` and no `uses`, like the checker. In the literal's text, the n-th `{…}` is replaced by `p(n)`: PostgreSQL's `pg_param` gives `$1`, `$2`, …, and SQLite's gives `?`. So `` sql`… where owner = {owner} and kind = {kind}` `` has the text `… where owner = $1 and kind = $2`.
- **Parameter values.** A tag with `param` makes a record with a field `params: [P]`, which holds the parameters' values in the order they are written; `P` is the one type they all become. Each value is converted to a `P`, checked when the program is compiled:
  - a value that is a `P` stays as it is;
  - when `P` is `Json`, any value converts as an item of a `Json` list does (`json.of`, 2.12);
  - when `P` is a union with exactly one variant whose only field has the value's type, the value becomes that variant: with `type Param = Text(value: String) | Number(value: Int)`, `{owner}` of type `String` becomes `Param.Text(value: owner)`.

  Any other value is a compile error at its `{…}`. A literal with no `{…}`, in quotes or backticks, has `params: []`.
- **A tag without `param` reads its braces as text.** It has no parameters to fill in, so in its tagged template `{` and `}` are characters like any other, on one line or over many. CSS, JSON, GLSL, WGSL or Tcl is written as it is, with no `\{` (chosen 2026-12-09).
  - Escapes are still read as in any template, so `` \` `` writes a backtick and `\\` a backslash (for a maintainer's review). `\{` still writes `{`.
  - Nothing else changes: under a tag with `param`, and in a template with no tag, `{…}` is filled in as before. Which kind a tag is comes from its declaration, not its name.

```kavach
// In package ui:
pub(out) type Style {
    text: String
}

/// A style sheet, checked when the program is compiled.
pub(out) literal css: Style check check_css language "css"

fn check_css(text: String) -> [LiteralProblem] { … }

// In a program:
use ui.{css}

const sheet = css`
    .button {
        padding: 4px 8px;
        color: #fff;
    }
    `
// sheet.text is ".button {\n    padding: 4px 8px;\n    color: #fff;\n}"
```


```kavach
use pg.{sql}

fn orders_of(db: Client, owner: String, newest: Int) -> [Order] ! PgError uses Net {
    // The text is "select id, item from orders where owner = $1 and id > $2";
    // owner and newest travel apart, as `Json` values.
    try db.query<Order>(sql`select id, item from orders where owner = {owner} and id > {newest}`)
}
```

- **Checking.** The compiler runs `f` on each literal's text. Each problem is reported at its place in the literal: an error, or a warning when its `warning` is true. In a literal over lines, `at` counts characters of the text the checker gets, with the common indentation removed, and the problem is shown on its own line in the source. In a tagged template, the checker gets the text with the placeholders in, so it checks what the database gets: each escape counts as the one character it stands for, and a problem inside a placeholder is shown at its `{…}`. A checker or `param` function that panics or runs longer than a second is a compile error that names the tag, on the literal's line (on its first line, for a literal over lines).
- **A suggested fix.** A problem may carry `fix`: the text that goes in place of the characters it marks, `at` to `at + length`. The editor offers it as a quick fix (13.12), `kavach check --format json` gives it as the message's edit (13.6), and `kavach fix` applies it (10.5), when it adds no error. The tag's package knows its language, so its fix counts as one with one right answer (for a maintainer's review).
  - A fix is used only where it can be written in the literal as it is: the characters it replaces stand in the source as they are, with no escape, no `{…}` and no removed indentation among them, and its text holds no `"` or line break in quotes, and no `` ` ``, `\`, `{` or line break in a tagged template. Otherwise, and when it is the very text it would replace, the problem is shown without it (for a maintainer's review).

```kavach
// In package pg:
fn check_sql(text: String) -> [LiteralProblem] {
    const at = text.index_of("selct") ?? -1
    if at < 0 {
        return []
    }
    [LiteralProblem(at: at, length: 5, message: "no keyword `selct`", fix: "select")]
}

// In a program:
const bad = sql"selct id from orders"      // error at `selct`; `kavach fix` writes `select`
```

- **A checker that gives the value.** The checker may instead be `fn f(text: String) -> T ! [LiteralProblem]`: it reads the text and gives the literal's value itself, or fails with what it found ([decision 0163](../../decisions/0163-tagged-literals-give-values.md)). It runs once for each literal, when the program is compiled, as any checker does, and its value goes into the program as a constant: when the program runs, the text is not read again and the checker does not run. Each problem it fails with is a compile error, even one marked `warning`, as the literal then has no value. `T` needn't hold the text; it must be a type a constant can be made of: whole numbers, `Float`, `Float32`, `Bool`, `Char`, `String`, lists of these, and records and unions (not generic ones) of these. Any other type (a map, an optional, `Bytes`, `Decimal`, a function, …) is a compile error at the tag. Such a tag takes no `param`, as its value can't hold values known only when the program runs.

```kavach
// In package ui:
pub type Size {
    pub width: Int
    pub height: Int
}

/// A size written `width x height`, read when the program is compiled.
pub literal size: Size check read_size

fn read_size(text: String) -> Size ! [LiteralProblem] {
    const parts = text.split("x")
    if parts.len() != 2 {
        fail [LiteralProblem(at: 0, length: text.len(), message: "a size is `width x height`", hint: "1280x720")]
    }
    const width = Int(parts[0]) catch _ => fail [LiteralProblem(at: 0, message: "the width isn't a number")]
    const height = Int(parts[1]) catch _ => fail [LiteralProblem(at: parts[0].len() + 1, message: "the height isn't a number")]
    Size(width: width, height: height)
}

// In a program:
use ui.{size}

const window = size"1280x720"      // Size(width: 1280, height: 720), made when compiled
const bad = size"1280"             // compile error: a size is `width x height`
```

- **A checker that reads a file.** `schema "path"` on the tag's line gives the checker one file's text beside the literal's: the checker is then `fn f(text: String, schema: String)`, with either result above. So a query can be checked against the tables a program declares, and a wrong table or column is a compile error at its literal ([decision 0187](../../decisions/0187-a-tag-checker-reads-one-file.md)).
  - The file is read from the root of the package the literal is written in (10.16): the folder with its `kavach.toml`, or a lone file's own folder. The package declares the tag; each program that uses it keeps its own file at that path.
  - The path follows `embed`'s rules (10.16): written with `/`, never absolute, and never leaving the package, by `..` or by a link. A path that breaks one is a compile error where the tag names it.
  - The file is read as `embed_text` reads one: UTF-8, as it is. A missing file, a folder, or text that isn't UTF-8 is a compile error at the first literal that needs it, naming the path and the folder it was looked for in; the literals that need it are not checked.
  - `schema? "path"` makes the file optional: when it is missing, the checker gets `""` and checks what it can without it, such as the syntax. So a package can offer schema checks only to the programs that keep a schema file. A folder, or text that isn't UTF-8, is still a compile error.
  - It is read once per build, however many literals use it, and it is part of the build: `kavach run --watch` and `--hot` (10.5) watch it, as they watch embedded files. Its text goes to the checker only, not into the program.
  - The checker stays as every checker is: pure, with no `uses`, within its second. It sees the one file it is given and nothing else.

```kavach
// In package pg:
pub(out) literal sql: Query check check_sql param pg_param schema "db/schema.sql" language "sql"

fn check_sql(text: String, schema: String) -> [LiteralProblem] { … }

// db/schema.sql, in the program's package:
//   create table orders (id bigint, item text, owner text);

// In the program:
const mine = sql"select id, item from orders where owner = $1"
const bad = sql"select colour from orders"     // compile error from check_sql: no column `colour` in `orders`
```

```kavach
// In package pg, for programs with or without a schema file:
pub(out) literal sql: Query check check_sql param pg_param schema? "db/schema.sql" language "sql"

// In a program with no db/schema.sql, check_sql gets "" and checks the syntax only:
const mine = sql"select id, item from orders where owner = $1"
const bad = sql"select from where"              // compile error from check_sql: a syntax error
```

- **Only a literal makes one.** The record's text field isn't `pub`, so outside its package a `T` comes only from a literal (10.1); inside, its own code may still build one. A function that makes a `T` from text known only when the program runs (migrations read from files, a query builder) is marked `audited fn`, and `kavach audit` lists each call of it, as it lists `reveal` and `unsafe`.
- **Tests.** Generated tests (11.4) don't make a `T` from made-up text: a function that takes one is tested through its `example` clauses and `test` blocks, which write literals.
- **Joining.** `sql"…" + sql"…"` is not part of this version.
- **Colours in editors.** The language server (`kavach lsp`, 13.12) colours the text of a literal by the `language` its tag's declaration names, whatever the tag is called. It sends the colours as semantic tokens: keywords, strings, numbers and comments, and in JSON and CSS the names before a `:` as properties. So every editor with a language client shows them, and no editor needs a setting for each tag. The server knows `sql`, `json` and `css`; text in any other language, or under a tag with no `language`, is coloured as plain text. Each `{…}` in the template of a tag with `param` stays Kavach code; under a tag without `param`, braces are coloured as the language's text.

```kavach
// In package lite:
pub(out) literal script: Query check check_sql language "sql"

// In a program:
use lite.{script}

const q = script"select id from orders -- newest first"   // `select` and `from` as keywords, the comment as a comment
```

```kavach
/// One problem a tag's checker found (built in, every program has it).
pub type LiteralProblem {
    pub at: Int                // a character index into the text
    pub length: Int = 1
    pub message: String
    pub hint: String = ""
    pub warning: Bool = false
    pub fix: String? = none    // what goes in place of characters `at` to `at + length`
}
```
