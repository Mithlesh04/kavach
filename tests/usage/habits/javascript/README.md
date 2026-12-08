# habits/javascript

What people used to JavaScript write in Kavach. Each `misuse` case is refused with the code spec [13.6](../../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) gives it, or warned about where the spec makes the mistake a warning, and its `Fix:` is the Kavach way. Each `recipes` case is a common JavaScript snippet, written in Kavach.

Lambdas (`x => x * 2`), `filter`, `map`, `push`, `?.`, `??` and destructuring work in Kavach as they do in JavaScript. A template is written in backticks, with `{x}`, not `${x}`.

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-habits.cases.toml](misuse-habits.cases.toml) | misuse | negative, 11 rows | `var`, `null`, `undefined`, `.length`, `console.log`, `\|\|`, `"text" + number`, text as a condition, `slice`, `reverse`, `;` |
| [misuse-dollar-brace-in-a-template](misuse-dollar-brace-in-a-template.kav) | misuse | warning | `${total}` in a template writes the `$` too, with a warning |
| [misuse-change-outside-in-for-each](misuse-change-outside-in-for-each.kav) | misuse | warning | `total += p` inside `for_each` changes only the lambda's copy |
| [recipes-filter-map-join](recipes-filter-map-join.kav) | recipes | positive | `filter`, `map` and `join` in one chain, with a template |
| [recipes-spread-to-with](recipes-spread-to-with.kav) | recipes | positive | `{...defaults, theme: "dark"}` becomes `defaults with { theme: "dark" }` |
| [conformance: var-is-not-kavach](../../../conformance/01-basics/var-is-not-kavach.kav) | misuse | conformance | `var`: already a conformance test, linked, not copied |
| [conformance: logic-is-written-in-words](../../../conformance/01-basics/logic-is-written-in-words.kav) | misuse | conformance | `!ready` |
| [conformance: no-semicolons](../../../conformance/01-basics/no-semicolons.kav) | misuse | conformance | `const x = 1;` |
| [usage: operators/logic/misuse-double-ampersand](../../operators/logic/misuse-double-ampersand.kav) | misuse | usage | `&&` |
| [usage: list/contains/misuse-includes](../../list/contains/misuse-includes.kav) | misuse | usage | `includes` |
| [usage: list/any/misuse-some](../../list/any/misuse-some.kav) | misuse | usage | `some` |
| [usage: list/all/misuse-every](../../list/all/misuse-every.kav) | misuse | usage | `every` |
| [usage: list/for-each/misuse-camel-case](../../list/for-each/misuse-camel-case.kav) | misuse | usage | `forEach` |
| [usage: list/index-of/misuse-camel-case](../../list/index-of/misuse-camel-case.kav) | misuse | usage | `indexOf` |
| [usage: stream/find-index/misuse-javascript-name](../../stream/find-index/misuse-javascript-name.kav) | misuse | usage | `findIndex` |
| [misuse-async-await](misuse-async-await.kav) | misuse | negative | A JavaScript habit: `async` and `await` are refused; any Kavach function can wait, so the call is written plainly (Known-bug) |
| [misuse-try-catch-block](misuse-try-catch-block.kav) | misuse | negative | A JavaScript habit: a `try { … } catch (e) { … }` block is refused; Kavach handles a call's error with `catch` right after the call (Known-bug) |
