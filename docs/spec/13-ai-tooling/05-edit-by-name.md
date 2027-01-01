# 13.5 Edit by name, not by text: `kavach edit`

The assistant writes only the new code. It never repeats unchanged lines to place an edit:

```
kavach edit replace orders.total_paid < new_fn.kav    # replace one declaration
kavach edit add-field Order "discount: Decimal = 0"   # add a field
kavach rename Order.amount total                       # rename everywhere, safely
```

- **The name** may be as short as it is clear: `total_paid`, or with its module, `orders.total_paid`. A part is named after what holds it: a field or method `Order.amount`, a variant `Shape.Circle`, a variant's field `Shape.Circle.size`, a parameter `total_paid.orders`. When a name could be several declarations, the command lists them and changes nothing.
- **Where:** inside a project, its whole workspace (10.14), tests included. A file that is a program of its own is given last: `kavach rename total sum shop.kav`.
- **Checked before it is saved.** If the change breaks the build, nothing is written and the errors come back (13.6), with exit code 1. An error the program already had doesn't stop an `edit`, which may be there to mend it. A `rename` needs a program without errors, as it could miss a use otherwise.
- **`replace`** reads the new code from standard input and gives it the indent of the old. The old doc comment stays, unless the new code has one.
- **`add-field`** puts the field last, after the type's other fields and before its invariants and methods.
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

The editor's rename (13.12) works the same way, and `kavach mcp` offers them too (13.8).
