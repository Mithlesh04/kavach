# 1.5 Names

- Made of letters (any Unicode script), digits and `_`. Must not start with a digit. Letters are Unicode's identifier characters (UAX 31), vowel signs and the other marks a script writes with its letters included.
- `snake_case` for variables, functions and modules.
- `PascalCase` for types, union variants, interfaces, capabilities and agents.
- A name in a script with no capital letters, such as `名前`, fits both styles.

The compiler enforces these styles: a name in the wrong style is an error that carries its fix, which `kavach fix` and the editor's quick fix apply, renaming the declaration and every use. `kavach fmt` sets only the layout and never renames (12.7), so a file it formats keeps every name it had. Two names `kavach fix` leaves alone, and says so: a `pub` name, which other files may use, and one whose fixed spelling is already taken. One style across all Kavach code makes every codebase look familiar.

A name written in another style finds the right one. When an unknown name, a field or a named argument differs from one in scope only in capitals and `_`, the error offers it, however long the name is:

```kavach
type Button {
    on_click: Int
}

fn main() {
    const b = Button(onClick: 1)    // error: `Button` has no field `onClick`; did you mean `on_click`?
    print(b.onClick)                // error: `Button` has no field `onClick`; did you mean `on_click`?
}
```

A name that mixes letters from different scripts (for example a Latin `a` and a Cyrillic `а` in one name) is a **warning**: look-alike letters can hide malicious code. Names written fully in one script, such as `名前`, are fine.
