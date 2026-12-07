# std.math.mean

`math.mean(xs)` is not a function: the average of a list is the list method `xs.mean(x => x)` (14.2), and `math.mean` is a compile error that names it ([14.5](../../../../docs/spec/14-standard-library/05-math.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Only its misuse is a case here.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | not a function: it can't be called correctly |
| n/a | forms | | as for basic |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | as for basic |
| n/a | types | | as for basic |
| n/a | nest | | as for basic |
| n/a | chain | | as for basic |
| n/a | places | | as for basic |
| n/a | mix | | as for basic |
| n/a | edges | | as for basic |
| [misuse-list-method](misuse-list-method.kav) | misuse | negative | math.mean of a list variable |
| n/a | fails | | it never compiles, so it never runs |
| n/a | recipes | | the average of a list is the list method `xs.mean(x => x)`, in its own item |
| n/a | stages |  | it never compiles, at any stage |
| [conformance: math-mean-is-a-list-method](../../../conformance/14-standard-library/math-mean-is-a-list-method.kav) | misuse | conformance | already a conformance test, linked, not copied |
