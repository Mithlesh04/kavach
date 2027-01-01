# Changelog

What changed in each published version of the Kavach extension.

## 1.3.0

For Kavach 1.3.

- Renaming a variable that a pattern takes, as in `const { amount } = order`, keeps the field: `{ amount: price }`.

## 1.2.0

For Kavach 1.2.

- The pipe `|>` is coloured as an operator.

## 1.1.0

For Kavach 1.1.

- Debugging: `F5` in a `.kav` file builds the program for a debugger and starts the C/C++ extension's or CodeLLDB's debugger on it, with breakpoints on Kavach lines, stepping, the call stack and the values of variables. It needs `kavach` 1.1 or later, and says so when it finds an older one.

## 1.0.0

For Kavach 1.0. It needs `kavach` 1.0 for everything but highlighting.

- **Run** links above `fn main`, above each `example` line and above each `test` block. Their output goes to the **Kavach: Run** panel.
- Words that are keywords only in one place, such as `inout`, `select` and `after`, are coloured only there.
- A tagged literal is coloured by the language its tag declares, whatever the tag is called.
- Colours for the JSON names of fields.

## 0.2.0

The first version on the VS Code Marketplace and Open VSX.

- Syntax highlighting for `.kav` files and ```` ```kavach ```` blocks in Markdown, and a file icon for `.kav` files.
- Comment toggling, bracket matching, auto-closing, auto-indent, and `///` continuing on Enter.
- Through the language server (`kavach lsp`): errors as you type, hover, go to definition, find references, "N uses" above declarations, the call hierarchy, rename, completion, quick fixes, and colors for imported names and built-in methods.
- The `kavach.path` setting and the **Kavach: Restart language server** command.
