# habits/python

What people used to Python write in Kavach. Each `misuse` case is refused with the code spec [13.6](../../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) gives it, and its `Fix:` is the Kavach way. Each `recipes` case is a common Python snippet, written in Kavach.

Many Python habits work in Kavach as they are: `and`, `or`, `not`, chained comparisons (`0 <= i < n`), `for x in xs`, slices (`xs[1:3]`, `xs[::-1]`) and `print(a, b)`.

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-habits.cases.toml](misuse-habits.cases.toml) | misuse | negative, 10 rows | `None`, `True`, a list as a condition, `append`, `strip`, an f-string in a `const`, `r"…"`, `str(x)`, `sorted(xs)`, `elif` |
| [misuse-braces-without-f](misuse-braces-without-f.kav) | misuse | warning | `"{user}"` without the `f` is printed as written, with a warning |
| [misuse-star-args](misuse-star-args.kav) | misuse | negative | Separate values for a function that takes one list |
| [misuse-numpy-names.cases.toml](misuse-numpy-names.cases.toml) | misuse | negative, 9 rows | NumPy's names on a tensor: `ndim`, `size`, `clip`, `astype`, `T`, `dot`, `tolist`, `concat`, `cat` |
| [recipes-paid-orders-total](recipes-paid-orders-total.kav) | recipes | positive | A comprehension and an f-string become `filter`, `sum` and a template |
| [recipes-a-copy-is-a-copy](recipes-a-copy-is-a-copy.kav) | recipes | positive | `b = a`, then a push: only `b` changes |
| [recipes-last-and-first-three](recipes-last-and-first-three.kav) | recipes | positive | `if not xs`, `xs[-1]` and `xs[:3]` become `is_empty()`, `xs[#1]` and `xs[:3]` |
| [conformance: f-strings-are-not-kavach](../../../conformance/01-basics/f-strings-are-not-kavach.kav) | misuse | conformance | `print(f"…")`: already a conformance test, linked, not copied |
| [conformance: r-strings-are-not-kavach](../../../conformance/01-basics/r-strings-are-not-kavach.kav) | misuse | conformance | `r"\d+"` |
| [conformance: triple-quotes-are-not-kavach](../../../conformance/01-basics/triple-quotes-are-not-kavach.kav) | misuse | conformance | `"""…"""` |
| [conformance: tuple-assignment-needs-parentheses](../../../conformance/01-basics/tuple-assignment-needs-parentheses.kav) | misuse | conformance | `a, b = b, a` |
| [conformance: conditions-must-be-bool](../../../conformance/04-control-flow/conditions-must-be-bool.kav) | misuse | conformance | `if count:` with a number |
| [conformance: no-rest-parameters](../../../conformance/03-functions/no-rest-parameters.kav) | misuse | conformance | `total(4, 8, 15)` |
| [conformance: a-quoted-string-that-looks-like-a-template-warns](../../../conformance/01-basics/a-quoted-string-that-looks-like-a-template-warns.kav) | misuse | conformance | `"Hello, {name}"` and `"a\nb"` |
| [usage: list/len/misuse-len-function](../../list/len/misuse-len-function.kav) | misuse | usage | `len(xs)`, in the list's folder |
| [usage: list/swap/misuse-python-swap](../../list/swap/misuse-python-swap.kav) | misuse | usage | `xs[i], xs[j] = xs[j], xs[i]` |
| [usage: list/ops-refused.cases.toml](../../list/ops-refused.cases.toml) | misuse | usage | `xs[-2]`, row `written-negative-two` |
| [usage: json/len/misuse-python-len](../../json/len/misuse-python-len.kav) | misuse | usage | `len(doc)` on a `Json` |
| [conformance: tensor-numpy-names-are-errors](../../../conformance/14-standard-library/tensor-numpy-names-are-errors.kav) | misuse | conformance | `t.rank()` names `t.dims()` |
| [misuse-def](misuse-def.kav) | misuse | negative | A Python habit: `def` for a function is refused; Kavach declares a function with `fn` |
| [misuse-import](misuse-import.kav) | misuse | negative | A Python habit: `import math` is refused; Kavach brings in a standard module with `use std.math` |
