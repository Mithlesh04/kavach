# 14.22.9 Menus

A desktop program has a menu bar under its title (File, Edit, View) and a menu that opens where the person clicks with the right button. These come from the system, so they look and work as every other program's menus do: keys move through them, screen readers read them, and they can reach outside the window. A program can still draw its own menus in a popup window (14.22.3); these are the system's.

| Method | Gives |
|---|---|
| `win.set_menu(items: [MenuItem]) ! WindowError` | Gives the window a menu bar of `items`, in place of the one before. `set_menu([])` takes the bar away |
| `win.show_menu(items: [MenuItem], x: Float, y: Float) ! WindowError` | Opens a menu of `items` with its top-left corner at `x`, `y`, in pixels from the window's top left, as `MouseMoved` gives them |

`MenuItem` is a union:

| `MenuItem` | Is |
|---|---|
| `Item(id: String, label: String, shortcut: String = "", enabled: Bool = true, checked: Bool = false)` | A command. Picking it gives `MenuChosen(id)`. `checked` shows a check mark beside it |
| `Submenu(label: String, items: [MenuItem], enabled: Bool = true)` | A menu of its own, opened from this line, or from the bar |
| `Separator` | A line between groups of items |

When the person picks an item, the window gets an event:

| `Event` | When |
|---|---|
| `MenuChosen(id: String)` | The person picked the item with this `id`, from the menu bar, a menu `show_menu` opened, or its shortcut |

```kavach
const menu = [
    MenuItem.Submenu(label: "&File", items: [
        MenuItem.Item(id: "open", label: "&Open...", shortcut: "Ctrl+KeyO"),
        MenuItem.Item(id: "save", label: "&Save", shortcut: "Ctrl+KeyS", enabled: changed),
        MenuItem.Separator,
        MenuItem.Item(id: "quit", label: "E&xit"),
    ]),
    MenuItem.Submenu(label: "&View", items: [
        MenuItem.Item(id: "wrap", label: "&Word wrap", checked: wrapping),
    ]),
]
try win.set_menu(menu)
```

A right click opens a menu where the pointer is, and picks come as events:

```kavach
let x = 0.0
let y = 0.0
for e in win.events() {
    match e {
        Event.MouseMoved(x: at_x, y: at_y) => {
            x = at_x
            y = at_y
        },
        Event.MouseButton(button, down) => if button == 1 and not down {
            try win.show_menu([MenuItem.Item(id: "copy", label: "&Copy", shortcut: "Ctrl+KeyC")], x, y)
        },
        Event.MenuChosen(id) => run_command(id),
        _ => {}
    }
}
```

- **A pick is an event,** not an answer: `show_menu` gives back at once, and the pick comes as `MenuChosen` among the window's events, as a pick from the bar does. A menu closed with no pick gives no event.
- `MenuChosen` comes without `listen_input()`, as `FileDropped` does: the person gave the program a command.
- **Shortcuts** are written as modifiers and a key joined by `+`: `Ctrl+KeyS`, `Ctrl+Shift+KeyZ`, `F5`. The modifiers are `Ctrl`, `Shift`, `Alt` and `Meta` (the Windows key, or Command on a Mac), each at most once. The key is named by its place, as `Key` events name it (14.22): `KeyA` to `KeyZ`, `Digit0` to `Digit9`, `F1` to `F24`, `Enter`, `Escape`, `Tab`, `Space`, `Backspace`, `Delete`, `Insert`, `Home`, `End`, `PageUp`, `PageDown`, `ArrowUp`, `ArrowDown`, `ArrowLeft`, `ArrowRight`, `Minus`, `Equal`, `Comma`, `Period`, `Slash`, `Backslash`, `Semicolon`, `Quote`, `Backquote`, `BracketLeft` and `BracketRight`. The menu shows it beside the label, and pressing it while the window has the keyboard gives the item's `MenuChosen`, as a pick does. A disabled item's shortcut gives nothing. Any other text is a contract failure (7).
- **An `&` in a label** marks the next letter: with Alt, or while the menu is open, that letter picks the line, as `&File` opens File with Alt+F. `&&` shows one `&`.
- Every `Item` needs an `id` and a `label`, and every `Submenu` a `label`: an empty one is a contract failure. Two items may share an `id`; both give the same `MenuChosen`.
- **The program keeps the menu's state.** Picking a `checked` item doesn't change its check mark, nor does any pick enable or disable an item: the program calls `set_menu` again with the new values, as a menu is a picture of the program's state.
- `show_menu` with no items shows nothing. A `Separator` on the menu bar itself shows nothing.
- A menu bar takes its height from the inside of the window, so a `Resized` may come.
- On a closed window, both do nothing.
- They need `Window`.
- **Windows** has them, through the system's own menus ([decision 0207](../../../decisions/0207-menus-by-hand.md)). A shortcut's key going down doesn't come as a `Key` event, as with any shortcut a Windows menu takes; its key going up does. While a menu at a place is open, the window's events wait, and come after it closes.
- **Linux** and **macOS** have none yet: there they fail with `WindowError.Unavailable`, so a program draws its own menus instead.
- `window.menu_id` (14.22) is what both are built on, by the window's number.
- Under `kavach test`, the fake window (11.5) accepts both and shows nothing; the contracts are still checked. No one picks, so `MenuChosen` comes only when the test scripts it (11.8): `with Window = fake(events: [Event.MenuChosen(id: "save")])`.
