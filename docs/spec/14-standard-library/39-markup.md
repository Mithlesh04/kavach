# 14.39 std.markup

**Experimental** (12.8). `std.markup` says how text in a tag's content becomes an item (1.16, [decision 0323](../../decisions/0323-tags.md)). It is written in Kavach (`stdlib/markup/markup.kav`). A program that writes tags needn't name it; a package whose item type takes text implements its one interface.

```kavach
use std.markup.{FromText}

type Node: FromText {
    label: String

    fn from_text(value: String) -> Node {
        Node(label: value)
    }
}

fn row(children: [Node]) -> Int {
    children.len()
}

fn main() {
    const name = "Anna"
    print(<row>Hello, {name}</row>)      // 1: the item Node.from_text("Hello, Anna")
}
```

| Interface | Method | Called for |
|---|---|---|
| `FromText` | `fn from_text(value: String) -> Self` | Each text item of a tag's content whose `children` is a `[T]` and `T` isn't `String` |

It is a module, not a built-in name: a new built-in name needs a new edition (10.8), and a new module doesn't.
