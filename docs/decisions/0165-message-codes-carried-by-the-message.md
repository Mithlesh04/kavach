# 0165. Message codes carried by the message

- **Status:** Accepted
- **Date:** 2026-12-02
- **Changes:** the lexer, parser, resolver, checker and driver; rewrite R6 of the [compiler review](../architecture/compiler-review.md). Spec [13.6](../spec/13-ai-tooling.md#136-errors-that-carry-their-fix) is unchanged.

## Context

Every message has a stable code (spec 13.6), such as `unknown-name` or `can-fail`. Until now the driver found it afterwards, in `compiler/driver/src/codes.rs`, by looking for words in the message's text: a table of codes and words, tried in order, the first match winning.

That made the codes depend on the wording, which spec 13.6 says may change. Rewording a message could change its code without anyone noticing. Words filled into a message, such as a name or a reason, could match a word of another code. And a new message got whatever code its words happened to match.

## Decision

Each message is made with its code.

1. `Code` is an enum with one variant per code in spec 13.6. It lives in `kavach-lexer`, the first stage, and `kavach-ast` re-exports it, so every stage can use it.
2. `LexError`, `SyntaxError` and the resolver's `Diagnostic` (which the checker uses too) have a `code` field. Each function that makes a message (`error`, `warn`, `error_here`, …) takes the code as an argument.
3. The driver copies the code into its `Message`, whose `code` stays the text tools see (`Code::as_str`). Messages the driver makes itself (embedded files, a test file with no module, file and function length) get their code where they are made.
4. The word table is gone.

Every message kept the code the word table gave it. A check compared both, over every conformance test and the driver's tests, before the table was removed.

## Consequences

- A message's wording can change without changing its code.
- A new message must say its code where it is made, so its kind is a choice, not a side effect of its words.
- Some messages had codes that look wrong (for example, "`x` is not a known type" is `type-mismatch`, and "the field `x` is declared twice" is `check`). They keep those codes for now: changing a code is a separate change.
- Where the words filled into a message used to decide the code (a reason, a deprecation note written by the user), the code is now the one the message's own words give.

## Alternatives considered

- **Keep the table and test it more.** The codes would still depend on the wording, which spec 13.6 says may change.
- **One enum variant per message.** It would allow tests per message, but means hundreds of variants; the code is what tools need.
- **`Message.code` as the enum.** The interpreter makes messages too (a literal checker's `literal`, an AI model's `model`), and the text field serves every tool as it is. Changing it buys nothing now.
