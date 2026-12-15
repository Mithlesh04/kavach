# 1.4 Variables

```kavach
const name = "Anna"    // a constant: never changes
let count = 0          // a variable: can change
count += 1

const limit: Int = 10  // an explicit type is optional
```

- `const` names a value that never changes; `let` names a variable ([decision 0034](../../decisions/0034-const-and-let.md)). Use `const` unless the value must change.
- Assigning to a `const`, or calling a method that changes it (`push`), is a compile error that says to use `let`.
- `var` is not Kavach: writing it is a compile error that says to write `let`.
- Nor is `let mut`: a `let` can already change. `let mut count = 0` is a compile error that says to write `let count`.
- A name must not be declared twice in the same scope. Inner scopes may reuse a name. [1.15](15-reusing-names.md) says which names may be reused, and for what.
- So two functions can't share a name: Kavach has no overloading. Where other languages overload, a function takes a default argument (3.2), a union (2.6) or a generic type (2.9), or the two get different names. The error says so, and calls go to the first function.
- Every name must be declared. Using an unknown name is a compile error, and the error suggests similar names (`did you mean total?`). Setting one, as in `total = 5`, is the same error, and says to write `let total = 5`.
- Declarations at the top of a module (`fn`, `type`, `interface`, …) can be used anywhere in that module, before or after they appear. Local variables can be used only after their `const` or `let`.
- A variable that is never used (a `const`, a `let`, a name a pattern takes, `...rest`, a `for` variable, a `catch` name) gets a warning, so code being written still runs. Only code reads a name: the same word in quotes, in a comment or in a `deprecated`'s `fix` (12.6) doesn't. A name starting with `_` (`_draft`, or `_` alone) is unused on purpose and gets none. Functions, methods, types and module constants nothing uses get one too (10.1). `_` alone is not a name: it throws the value away, so it may be written any number of times and is never read; reading it (`print(_)`) is a compile error that says to give the value a name, such as `_t`.
- A never-used variable that hides a `let` of the same name in an outer scope says so, since it is almost always meant to change that one: `let total = total + i` inside a loop makes a new `total`. The warning says to write `total = total + i`.
- A function or method parameter that the function never reads gets a warning too: "`times` is never used: remove it, or name it `_times` if it must stay". A read inside a lambda in the body counts, and so does a read in a `require` or `ensure` (7.1, 7.2), since the contract is checked at every call, or in another parameter's default (3.2). An `inout` parameter (3.9) that is only written is used, as the caller reads it. `self`, and a parameter named `_` or starting with `_`, get none. Nor does one whose signature something else fixes: a method that implements an interface or a capability (2.8, the operators of 2.16, 8.2), a function used as a value anywhere in the program (passed, stored, or named by a `literal`'s `check` or `param`; 3.4, 10.15), `main`, an agent's `on` handler (8.3), a `gpu fn` (15) and a function with no body (`extern`, 10.7). A lambda's parameters get no warning.

  ```kavach
  fn repeat(text: String, times: Int) -> String {   // warning: `times` is never used
      text
  }

  fn shout(text: String, _times: Int) -> String {   // `_times`: kept on purpose
      text.upper()
  }

  fn twice(text: String, times: Int) -> String     // read only by the contract: used
      require times == 2
  {
      text + text
  }
  ```
- Native code doesn't compute a value nobody reads, when computing it does nothing a program could see: an unused `...rest` makes no list.
