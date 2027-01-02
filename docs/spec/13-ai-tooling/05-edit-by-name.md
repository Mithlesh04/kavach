# 13.5 Edit by name, not by text: `kavach edit`

The assistant writes only the new code. It never repeats unchanged lines to place an edit:

```
kavach edit replace orders.total_paid < new_fn.kav    # replace one declaration
kavach edit add-field Order "discount: Decimal = 0"   # add a field
kavach edit add-param orders.total "rate: Int" 5      # add a parameter, and 5 in every call
kavach rename Order.amount total                       # rename everywhere, safely
```

- **The name** may be as short as it is clear: `total_paid`, or with its module, `orders.total_paid`. A part is named after what holds it: a field or method `Order.amount`, a variant `Shape.Circle`, a variant's field `Shape.Circle.size`, a parameter `total_paid.orders`, a variable `total_paid.sum`. Of several variables with one name in a function, a line says which: `total_paid.sum:12`, the one declared on line 12, and `total_paid.sum:12:20` the one at its column 20, for two on one line. When a name could be several declarations, the command lists them and changes nothing.
- **Where:** inside a project, its whole workspace (10.14), tests included. A package in the project's folder that depends on it by `path`, or that it depends on so, belongs to this too, though no `[workspace]` lists it, and it is the same from inside that package. Every command of 13.13 to 13.15 that says "workspace" means these packages. A file that is a program of its own is given last: `kavach rename total sum shop.kav`.
- **Checked before it is saved.** If the change breaks the build, nothing is written and the errors come back (13.6), with exit code 1. An error the program already had doesn't stop an `edit`, which may be there to mend it. A `rename` needs a program without errors, as it could miss a use otherwise.
- **`replace`** reads the new code from standard input and gives it the indent of the old. The old doc comment stays, unless the new code has one.
- **`add-field`** puts the field last, after the type's other fields and before its invariants and methods.
- **`add-param`** puts the parameter last, and gives its value, by name, in every call, `example` clauses and tests included: `orders.total(items, rate: 5)`. Without a value the parameter needs a default, `"rate: Int = 5"`, and no call changes. A method that answers an interface's changes with the interface and all that answer it.
- **Deleting a parameter,** `kavach delete orders.total.rate`, takes its argument out of every call. It is refused while the function uses it, with the lines. An argument that called something is named in the answer, as that call no longer runs: `note: src/shop.kav:4 no longer runs \`next()\``.
- **`rename`** finds every use through the compiler, not by text, so a parameter of the same name keeps its own:

  ```
  kavach rename Order.amount total
  ```

  ```kavach
  Order(id: 1, total: amount)          // `amount` is a parameter here
  const { total: amount } = order      // was `{ amount }`: the variable keeps its name
  ```

  An interface's or a capability's method is renamed in every type that answers it, and in the `can`, `limit`, `approve` and `uses` that name it. A new name that something else already has where the old one is used is refused, even when the program would still compile, as it could mean something else there.
- **What a rename can't see:** comments, texts, and what is outside the program. A renamed field is another key in JSON (2.12), in saved files and in other programs' requests, so in a program that uses `std.json` the command says so.

- **A variable that takes a field by name** still takes it: after `kavach rename total.amount price`, `const { amount } = order` is `const { amount: price } = order`.

The editor's rename (13.12) works the same way, and `kavach mcp` offers them too (13.8).
