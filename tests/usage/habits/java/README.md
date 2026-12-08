# habits/java

What people used to Java write in Kavach. Each `misuse` case is refused with the code spec [13.6](../../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) gives it, or warned about where the spec makes the mistake a warning, and its `Fix:` is the Kavach way. Each `recipes` case is a common Java snippet, written in Kavach.

Kavach has no classes and no inheritance: a record holds the data and its methods, and an interface is what several types promise. Values are copied, not shared, so a method can't change a list it was given unless the parameter is `inout`.

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-habits.cases.toml](misuse-habits.cases.toml) | misuse | negative, 6 rows | `"Total: " + total`, `size()`, `equals`, `int`, `;`, `add` |
| [misuse-push-onto-a-parameter](misuse-push-onto-a-parameter.kav) | misuse | negative | A method adds to the list it was given |
| [misuse-return-null](misuse-return-null.kav) | misuse | negative | `return null` when nothing is found |
| [misuse-tab-in-quotes](misuse-tab-in-quotes.kav) | misuse | warning | `"Name:\tAsha"` prints the backslash |
| [misuse-overload-by-type](misuse-overload-by-type.kav) | misuse | negative | Two methods of one name, for an `Int` and a `String` |
| [recipes-class-to-record](recipes-class-to-record.kav) | recipes | positive | A class with a constructor and a method becomes a record |
| [recipes-interface-and-implements](recipes-interface-and-implements.kav) | recipes | positive | `implements` becomes `type Square: Shape` |
| [conformance: no-overloading](../../../conformance/01-basics/no-overloading.kav) | misuse | conformance | Overloading by count: already a conformance test, linked, not copied |
| [conformance: no-semicolons](../../../conformance/01-basics/no-semicolons.kav) | misuse | conformance | `const x = 1;` |
| [usage: syntax/fn/misuse-two-functions-one-name](../../syntax/fn/misuse-two-functions-one-name.kav) | misuse | usage | Overloading, fixed with two names |
| [misuse-class-extends](misuse-class-extends.kav) | misuse | negative | A Java habit: `class Dog extends Pet` is refused; Kavach has no classes and no inheritance, so a record type implements an interface (Known-bug) |
| [misuse-switch](misuse-switch.kav) | misuse | negative | A Java habit: `switch` with `case` labels is refused; Kavach chooses with `match`, whose arms cover every value (Known-bug) |
| [misuse-throw](misuse-throw.kav) | misuse | negative | A Java habit: `throw` for an error is refused; a Kavach function gives its error back with `fail`, and the caller handles it with `catch` (Known-bug) |
