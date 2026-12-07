# habits/rust

What people used to Rust write in Kavach. Each `misuse` case is refused with the code spec [13.6](../../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) gives it, and its `Fix:` is the Kavach way. Each `recipes` case is a common Rust snippet, written in Kavach.

`fn`, `match`, `if let`, `.len()`, `.is_empty()`, `push` and `a..b` work in Kavach as in Rust. `let` alone already changes, and `const` is what never changes.

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-habits.cases.toml](misuse-habits.cases.toml) | misuse | negative, 6 rows | `let mut`, `i32`, `None`, `.iter()`, `to_uppercase`, `skip` |
| [recipes-option-to-optional](recipes-option-to-optional.kav) | recipes | positive | `if let Some(price) = menu.get(item)` becomes `if let price = menu[item]` |
| [recipes-question-mark-is-try](recipes-question-mark-is-try.kav) | recipes | positive | `Result<T, E>` and `?` become `T ! E` and `try` |
| [conformance: let-mut-is-not-kavach](../../../conformance/01-basics/let-mut-is-not-kavach.kav) | misuse | conformance | `let mut count = 0`: already a conformance test, linked, not copied |
| [conformance: logic-is-written-in-words](../../../conformance/01-basics/logic-is-written-in-words.kav) | misuse | conformance | `!ready` |
| [usage: dict/is-empty/misuse-bang](../../dict/is-empty/misuse-bang.kav) | misuse | usage | `!d.is_empty()` |
