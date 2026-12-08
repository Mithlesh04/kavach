# 0187. A tag's checker may read one file of the project

- **Status:** Accepted (points marked "for a maintainer's review" are open to change)
- **Date:** 2026-12-08
- **Changes:** spec [10.15](../spec/10-modules-and-packages/15-tagged-literals.md); the parser, the checker, the driver and the interpreter's literal checks. Extends [decision 0100](0100-tagged-literals.md), [decision 0142](0142-tagged-template-parameters.md) and [decision 0163](0163-tagged-literals-give-values.md); reads files as [decision 0152](0152-embedded-files.md) does
- **Note (2026-12-09):** amended: `schema? "…"` makes the file optional; a missing one reaches the checker as "" (a maintainer, from the pg packages' ask).

## Context

A tag's checker reads a literal's text and nothing else: it runs while the program is compiled, pure, with no `uses` and a one-second limit (decision 0100). So the `pg` package's `check_sql` can find a misspelled keyword, but not a table or column that doesn't exist: those are declared in the program's schema, which the checker can't see.

The pg, sql and sqlite packages asked (2026-12-06, to-do "Noted for later", item 1) for a checker that may read one file of the project, given beside the literal as `embed` reads it. A maintainer moved the ask to the front of the queue (2026-12-08). This changes what code run while compiling may see, so it gets a record.

## Decision

```kavach
// In package pg:
pub(out) literal sql: Query check check_sql param pg_param schema "db/schema.sql" language "sql"

fn check_sql(text: String, schema: String) -> [LiteralProblem] { … }

// In a program whose package holds db/schema.sql:
const bad = sql"select colour from orders"     // compile error from check_sql: no column `colour`
```

1. **`schema "path"` on the tag's line** names one file. The checker then takes two texts, `fn f(text: String, schema: String)`, with either result a checker has (`[LiteralProblem]`, or `T ! [LiteralProblem]` to give the value). It stays pure, with no `uses`, and within its second: the file's text is a value it is given, not something it reads.
2. **The file is read from the root of the package each literal is written in**, the folder with its `kavach.toml` (or a lone file's own folder), as `embed` reads from (spec 10.16). The package declares the tag; each program that uses it keeps its own file at that path.
3. **The path follows `embed`'s rules:** `/` on every system; an absolute path, a `\`, a `..` that leaves the root and a link that leads outside it are compile errors, shown where the tag names the path.
4. **The file is read as `embed_text` reads one:** UTF-8, as it is. A missing file, a folder or text that isn't UTF-8 is a compile error at the first literal that needs it, naming the path and the folder it was looked for in. The literals that need it are then not checked.
5. **Read once per build,** for each package root it is read from, however many literals use it. It is part of the build: `kavach run --watch` and `--hot` watch it as they watch embedded files. Its text goes only to the checker, never into the program, so both engines behave the same: the checker runs in the interpreter while compiling, as every checker does, before either engine gets the program.
6. **One file.** A tag names at most one; a project with several schema files joins them into one.

Chosen in this change, **for a maintainer's review**:

- **The word `schema`**, as the ask wrote it. It reads well for SQL, GraphQL and JSON Schema; a more general word (`reads`, `with`) would fit other uses, such as a theme file for `css"…"`.
- **Read from the literal's package, not the tag's.** The tag's package can't know a program's schema; a dependency's literals read from the dependency's own root, as its `embed` calls do.
- **One error for a file that can't be read**, at its first literal, not one at each: a project with fifty queries and no schema file gets one message.
- **Each literal's check gets the whole text,** so a checker that reads the schema parses it once for each literal, within that literal's second. Keeping a checker's reading of the file between literals would need a cache the checker can't see; it is left until a schema is found too large.

## Consequences

- A wrong table or column in a query is a compile error at its literal, with the checker's message.
- Code run while compiling can now see one named file of the program's package, never anything outside it, and nothing it wasn't given.
- A package whose own literals use such a tag needs the file in its own root too; a package that wants unchecked internal queries declares a second tag without `schema`.

## Alternatives considered

- **The file named in `kavach.toml`** (`[literals] sql = "db/schema.sql"`): each program chooses its path, but the tag's line no longer says what its checker reads, and every program must write the setting.
- **A program declaring its own tag over the package's type and checker:** needs the package to make its type and checker public, and lets a program make the package's `Query` from text it checks its own way.
- **Several files, or a folder:** more than the ask needs; one file can be made from several.
- **Letting the checker use `Fs`:** a checker that reads any file can't be kept pure, repeatable or inside the package.
