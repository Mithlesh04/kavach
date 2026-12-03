# 0163. Tagged literals that give their value

- **Status:** Accepted (a maintainer's choice, 2026-12-02)
- **Date:** 2026-12-02
- **Changes:** spec [10.15](../spec/10-modules-and-packages/15-tagged-literals.md) and [1.13](../spec/01-basics/13-module-constants.md#113-module-constants); the checker, the driver, the interpreter and KIR. Extends [decision 0100](0100-tagged-literals.md) and [decision 0142](0142-tagged-template-parameters.md)

## Context

A tagged literal's checker reads its text when the program is compiled, and gives only the problems it found. The literal's value is a record holding the text, so a package that wants more than the text (a style read from `css"…"`, a tree read from markup) must read the text again when the program runs. In native code, a module constant made from such a literal is worked out again at each read (spec 1.13), so the reading happens each time.

The UI framework asked for literals that cost nothing when the program runs (to-do step 7, item 2, ask 25). On 2026-12-02 a maintainer chose: a checker may give the built value, which goes into the program as a constant. The maintainer's standing rule applies: the smallest form that does the job.

## Decision

```kavach
pub literal size: Size check read_size

fn read_size(text: String) -> Size ! [LiteralProblem] { … }

const window = size"1280x720"      // the value read_size gave, made when compiled
```

1. **A second form of the checker:** `fn f(text: String) -> T ! [LiteralProblem]`, where `T` is the tag's type. It gives the value, or fails with the problems. The first form, `-> [LiteralProblem]`, is unchanged. The compiler tells them apart by the `!`.
2. **It runs once per literal, when the program is compiled**, where checkers run today, with the same limits (pure, no `uses`, one second). Its value is kept with the checked program. The interpreter makes the literal's value from it; native code makes it from constants (numbers, text constants, lists and records of them) where the literal is written. Neither runs the checker or reads the text again.
3. **Failing is always an error.** Each problem it fails with is reported at its place as an error, even one marked `warning`: a literal with no value can't compile.
4. **What `T` may be:** whole numbers, `Float`, `Float32`, `Bool`, `Char`, `String`, lists of these, and records and unions (not generic ones) of these. Those are what native code can write as constants with what it has today. Anything else is a compile error at the tag, naming the type that can't be a constant. `T` needn't hold the text.
5. **No `param`.** A tag that gives its value takes no parameters: the value is made when the program is compiled, and a parameter's value is known only when it runs.

## Consequences

- `css"…"` or markup can be read once, by the package, while the program compiles; a program pays nothing to read it again.
- The program carries the value, not the text: a large literal may make the executable a little larger than its text did.
- Native code makes the value again from constants at each evaluation, as it makes a text literal. That costs allocation, not reading: a module constant read in a loop builds its record each time.
- Today's literals, whose checkers give only problems, behave as before.

## Alternatives considered

- **A pair `(T, [LiteralProblem])`.** It allows warnings next to a value, but every failing checker must still invent a value to return.
- **A second function on the tag line (`build f`).** One more name to declare and keep in step with the checker, which has already read the text.
- **Making a native module constant once at start, in a global.** Native code has no global values today; it needs new KIR and work in both back ends. Left for later (Open questions in chapter 10).
- **Maps, optionals, `Bytes` and `Decimal` as values.** Each needs its own constant form in native code; none is needed by the asks yet.
