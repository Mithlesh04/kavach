# 1.16 Tags

**Experimental** (12.8). A **tag** is a function call written as HTML ([decision 0323](../../decisions/0323-tags.md)). People who know HTML, React or Vue can write a screen, a page or an email as tags, and the compiler checks it as the calls it stands for.

```kavach
fn cart(count: Shared<Int>) -> Node {
    <div class="card">
        <h1>Cart</h1>
        <p>Items: {count.get()}</p>
        <button on_click={() => count.update(n => n + 1)}>Add</button>
    </div>
}
```

## A tag is a call

`<name a={x} b="y">content</name>` means `name(a: x, b: "y", children: […content…])`. Types, defaults, missing and unknown arguments, hooks, `uses` and errors all work as for that call. There is no new kind of value and no cost while running. Calls keep working, and the two forms mix.

| Written | Means |
|---|---|
| `<hr />` | `hr()` |
| `<div class="a">…</div>` | `div(class: "a", children: […])` |
| `<button disabled>Save</button>` | `button(disabled: true, children: […])` |
| `<cart_row item={i} key={i.id} />` | `cart_row(item: i, key: i.id)` |
| `<roop.main>…</roop.main>` | `roop.main(children: […])` |
| `<p></p>` | `p()`: content with no items gives no `children` |

Any package may offer functions with a `children` parameter: a page's HTML, an email, an XML file.

## Where a tag starts

A `<` starts a tag where a value may start and a letter follows it right away. The token before decides: nothing, a line break, `(`, `[`, `{`, `,`, `:`, `=`, `=>`, an operator, or one of the keywords `return`, `and`, `or`, `not`, `in`, `try`, `if`, `match`, `while`, `assert`, `require`, `ensure`, `fail`, `catch` and `spawn`. After a name, a value, `)`, `]` or `}`, a `<` compares, or starts type arguments, as before.

```kavach
const page = <p>Hello</p>      // a tag
const cheap = price <limit     // less than
const ids = Shared<Int>(0)     // type arguments
```

No program changed meaning: no expression could start with `<` before, and a line that starts with `<` doesn't continue the line before (1.1). Inside `( )` and `[ ]`, where a line break doesn't end a statement, a missing comma before a tag on a new line reads as "less than".

## Names

- **A tag names a function,** or a module and its function: `<p>`, `<cart_row>`, `<roop.main>`. It is written as declared, in `snake_case`. `<CartRow />` is an error (`not-kavach`) that offers `<cart_row />`.
- **Only functions are looked up.** Variables and modules of that name are skipped, so in `for p in prices { <p>{p}</p> }` the tag is the function `p` and `{p}` the price. A variable could never be meant: a function value takes no named arguments (3.4). This is the one exception to 1.15's "one meaning in a scope".
- A built-in function's name can't be a component's, as today (1.15). A module may offer one under that name: `<log.print>`.
- **The closing tag repeats the name.** Another name is an error that says where the tag was opened: `` `</span>` doesn't close `<p>`, opened on line 4 ``.
- **A tag with no content ends with `/>`.** `<br>` with no closing tag is an error that says to write `<br />`.

## Attributes

| Form | Gives |
|---|---|
| `class="card"` | The text between the quotes, read as `"…"` is (1.7): no escapes, no holes |
| `width={120}` | Any expression |
| `disabled` | `true` |

- An attribute is a named argument. A wrong name, a wrong type or one given twice is the error it is for a call (`arguments`). A name that differs only in capitals or `_` is offered, for a call too: `onClick` gets "did you mean `on_click`?".
- A keyword can't name an attribute (`type`, `for`, `match`), as it can't name a parameter.
- Not taken, each an error that says what to write: spreading (`{...props}`), a `-` in a name (`data-id`), and a value with neither quotes nor braces (`width=120`).
- `children={list}` alone gives the list. Together with content it is an error.
- `key={…}` goes last, after the content, wherever it is written (3.11).

## Content

The content is the list given to `children`: its text, holes and tags, in order.

**Text** is shown as written, with its spaces as JSX leaves them, so people's habits and pasted code keep their meaning:

- A line break, with the spaces around it, is dropped at the start and end of each piece of text.
- Lines of text are joined with one space. Lines with no text count for nothing.
- Spaces inside a line stay: `Hello <b>Anna</b>` keeps its space. `{" "}` writes one where a line ends.

```kavach
<p>
    Hello
    Anna
</p>                         // the text "Hello Anna"
```

Quotes, backticks, keywords and a `//` inside a line are text. `{`, `}`, `<` and `>` as text go in a hole: `{"{"}`. A line of text that starts with `//` is an error, as it would be shown: a comment is written `{/* … */}`, which gives nothing, as `{}` does. An HTML entity such as `&nbsp;` is an error that shows the character to write.

**A hole** `{…}` holds an expression. Line breaks in it work as inside `( )`; inside the braces of an `if` or a `for` in it they end statements, as always. What it gives depends on its type, where `T` is the item type of `children`:

| The hole's type | Gives |
|---|---|
| `T` | That item |
| `[T]` | Its items, in order: `{names.map(n => <li>{n}</li>)}` |
| `T?` | Its item, or nothing for `none` |
| `String`, `Char`, a number, or a type with `Display` (1.11) | A text item |
| An optional of one of those | A text item, or nothing |
| `Bool` | An error that says to write `{if ok { … }}` |
| A `secret` value as text | An error, as in a template (8.7) |
| Anything else | `type-mismatch`, at the hole |

A number literal nothing else gives a type is shown as text, unless the items are numbers. A tag inside the content follows the same table.

**`if`, `if let`, `match` and `for`** in a hole work as in a list literal (2.2): an `if` with no `else` may give nothing, and a `for` gives one item a round. Each value they give follows the table, so `{if late { "Late" }}` works. A `match`'s value, as a whole, follows it. Several items a round need one element around them.

```kavach
<ul>
    {if late { "Late" }}
    {for name in names { <li>{name}</li> }}
</ul>
```

**Text and the values beside it that are always shown make one text item.** `Items: {count} in {city}` is one item, as `` `Items: {count} in {city}` `` would be. An optional, an `if`, a `match`, a `for` and a tag are items of their own, so `Items: {maybe}` is the text `Items: `, then a second text when `maybe` holds one. That keeps a sentence whole, for line breaking, screen readers and translation.

## How text becomes an item

When `T` is `String`, a text item is the text. For any other `T`, the type implements `std.markup`'s `FromText` (14.39), and a text item is `T.from_text(text)`. Text where `T` doesn't implement it is an error that names the type and the interface. With an interface as `T`, items are fine and text is an error.

```kavach
use std.markup.{FromText}

type Node: FromText {
    label: String

    fn from_text(value: String) -> Node {
        Node(label: value)
    }
}
```

**What `children` may be:** a list `[T]` whose `T` is known where the tag is written. Content for a `children` that is optional, frozen or limited in length is an error, and so is content whose `T` is a type parameter nothing else decides.

## Order, hooks and provided values

- The attributes are worked out first, in the order written, then the content, then `key`. That is the call's order (3.10).
- A tag whose function is a hook is a hook's call in that place, with every rule of 3.11: in a `for` or an `if` it needs `key={…}`.
- **Children are worked out before the function that holds them,** as a call's arguments are, which differs from React. `<dark_theme><page /></dark_theme>` runs `page()` first, so it can't see a theme `dark_theme` provides; `provide` (3.12) is how a value reaches what runs inside it.

```kavach
{provide Theme = Theme(dark: true) { <page /> }}   // `page` sees the dark theme
```

## Unfinished tags

While someone types `<di`, or forgets a `</p>`, the rest of the file keeps its meaning. A tag's start or text ends at a line that starts, with no space before it, with a word that begins a declaration (`fn`, `pub`, `type`, `const`, `use`, `hook`, `test`, `agent`, `interface`, `capability`, `extend`, `extern`, `literal`), and at a line that starts with a `}` closing a block around the tag. There is one error, at the tag left open, and every declaration after it is read.

`kavach fmt` indents a tag's content as it does a bracket's (12.7). It never joins or splits a line of content, as that could add or remove a space.

## Errors people will meet

| Written | The message says | Code |
|---|---|---|
| `onClick={…}` | did you mean `on_click`? | `arguments` |
| `type="checkbox"` | `type` is a keyword | `syntax` |
| `<CartRow />` | write `<cart_row />` | `not-kavach` |
| `<>…</>`, `{...props}` | what to write instead | `not-kavach` |
| `{ok and <p>Hi</p>}` | write `{if ok { <p>Hi</p> }}` | `not-kavach` |
| `&nbsp;` | write the character itself | `not-kavach` |
| `<p>` never closed | close it with `</p>` | `syntax` |
| `</span>` after `<p>` | where `<p>` was opened | `syntax` |
