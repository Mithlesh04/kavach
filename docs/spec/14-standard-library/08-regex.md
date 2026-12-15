# 14.8 std.regex

Regular expressions, with two engines:

| Function | Gives |
|---|---|
| `regex.new(pattern) -> Regex ! RegexError` | A pattern for the **linear-time** engine: matching takes time proportional to the text, whatever the pattern and the text. Safe for patterns and text from users |
| `regex.advanced(pattern) -> Regex ! RegexError` | Also allows lookahead and lookbehind (`(?=…)`, `(?<!…)`) and backreferences (`\1`). These can take very long on some text, so matching gives up after a fixed amount of work |

```kavach
use std.regex

const email = try regex.new("^[\w.+-]+@[\w-]+\.[\w.]+$")
print(email.is_match("anna@example.com"))      // true

const date = try regex.new("(?<year>\d{4})-(?<month>\d{2})")
const parts = date.named_captures("due 2026-10") ?? {:}
print(parts["year"] ?? "")                      // 2026
```

A string in quotes is exactly what is written (1.7), so `"\d+"` needs no escaping. The syntax is the common one: classes (`\d`, `\w`, `\s`, `[a-z]`), repetition (`*`, `+`, `?`, `{2,5}`, lazy `*?`), groups, named groups `(?<name>…)`, anchors `^ $ \b`, flags such as `(?i)` for ignoring case, and Unicode: `\w` and `\d` are letters and digits of every script, so `\d` matches `٣` as `Char.is_digit` does (14.2). Both engines take Unicode property classes: `\p{L}` is any letter and `\p{N}` any number, in every script, and `\P{L}` is anything but a letter.

Methods of `Regex`:

| Method | Gives |
|---|---|
| `is_match(text) -> Bool` | Whether the pattern matches anywhere in `text` |
| `find(text) -> String?` | The first match, or `none` |
| `find_all(text) -> [String]` | Every match that doesn't overlap the one before. A pattern may match no characters: `x*` finds `["", "xx", ""]` in `"axxb"`. Such a match counts as any other here, in `split` and in `replace_all`, but never right after the match before it |
| `captures(text) -> [String?]?` | For the first match: the whole match then each group, `none` for a group that didn't take part; or `none` without a match |
| `named_captures(text) -> {String: String}?` | For the first match: each named group that took part, by name, in the pattern's order; or `none` |
| `replace(text, new)`, `replace_all(text, new) -> String` | The text with the first or every match replaced by `new`; in `new`, `$1` and `${name}` insert a group (a string in quotes, `"${name}"`, fills nothing in), and `$$` writes one `$`: with the pattern `USD`, `replace_all("5 USD", "$$")` is `"5 $"` |
| `split(text) -> [String]` | The parts of `text` between matches; empty text gives one empty part, `[""]`, as `"".split(",")` is (14.2) |

A pattern written as a literal (`regex.new("[a-z")`), or a `const` set to one, is checked while compiling: a bad one is a compile error (`always-fails`, 7.7), not a `RegexError` when the program runs. The call still needs `try` or `catch`, as every call that can fail does (5.2). A `Regex` prints as `Regex("pattern")`. Two are equal when their patterns are.

`replace_all` builds its result in one walk over the matches. Inserting groups with `$1` costs no more than plain text: the time grows with the text's length only.

A pattern that isn't valid fails with a `RegexError`:

```kavach
pub type RegexError = BadPattern(at: Int)
```

- `BadPattern`: the pattern can't be read, or uses what its engine doesn't have, as a lookahead for `regex.new`. `at` is the character position in the pattern where the fault is found.

```kavach
const year = try regex.new("(\d{4}")          // error: always-fails: the group is never closed
const custom = regex.new(pattern) catch e => match e {    // `pattern` read from a file
    regex.BadPattern(at) => panic(`bad pattern at {at}`)
}
```

If an advanced pattern gives up on some text, that is a panic (5.6) saying so: for text from outside, prefer `regex.new`.

The work is counted for each search on its own, from where it starts to the match it finds. `find_all`, `replace_all` and `split` start a new count after each match, so a pattern that matches near every place it is tried runs over text of any length. A tokenizer's splitting pattern is one: GPT-2's needs `(?!\S)`, so it runs on the advanced engine.

```kavach
const words = try regex.advanced("'s|'t|'re|'ve|'m|'ll|'d| ?\p{L}+| ?\p{N}+| ?[^\s\p{L}\p{N}]+|\s+(?!\S)|\s+")
print(words.find_all("Hello world!  123"))    // ["Hello", " world", "!", " ", " 123"]
```

One very long match can still give up: GPT-2's pattern does on a run of a million spaces, which `\s+(?!\S)` takes in one match. A tokenizer for text from outside can split with `regex.new`, leaving out `\s+(?!\S)|`, and do that alternative's work itself: a run of whitespace with more text after it gives its last character to what follows.
