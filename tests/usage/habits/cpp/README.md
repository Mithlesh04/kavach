# habits/cpp

What people used to C++ write in Kavach. Each `misuse` case is refused with the code spec [13.6](../../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) gives it, and its `Fix:` is the Kavach way. Each `recipes` case is a common C++ snippet, written in Kavach.

Kavach frees memory by itself, has no pointers outside `unsafe` (6.4), and checks overflow and indexes. A parameter is a copy; `inout` does the job of a reference parameter (`int&`).

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-habits.cases.toml](misuse-habits.cases.toml) | misuse | negative, 5 rows | `printf`, `NULL`, `push_back`, `;`, `float` |
| [misuse-change-a-parameter](misuse-change-a-parameter.kav) | misuse | negative | Changing a parameter as if it were `int&` |
| [recipes-range-for-best-score](recipes-range-for-best-score.kav) | recipes | positive | `for (int s : scores)` becomes `for s in scores` |
| [recipes-whole-number-division](recipes-whole-number-division.kav) | recipes | positive | `/` and `%` on whole numbers, as in C++ |
| [conformance: conditions-must-be-bool](../../../conformance/04-control-flow/conditions-must-be-bool.kav) | misuse | conformance | `if (count)`: already a conformance test, linked, not copied |
| [conformance: no-semicolons](../../../conformance/01-basics/no-semicolons.kav) | misuse | conformance | `const x = 1;` |
| [conformance: logic-is-written-in-words](../../../conformance/01-basics/logic-is-written-in-words.kav) | misuse | conformance | `!ready` |
| [usage: operators/logic/misuse-double-ampersand](../../operators/logic/misuse-double-ampersand.kav) | misuse | usage | `&&` |
| [misuse-include](misuse-include.kav) | misuse | negative | A C++ habit: `#include` is refused; Kavach brings in a module with `use`, and `print` needs no module at all (Known-bug) |
