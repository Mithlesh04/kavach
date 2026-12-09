# 14.22.8 Accessibility

A screen reader (Narrator, NVDA, Orca, VoiceOver) reads a window aloud to a person who can't see it, and acts in it for them. It knows only what the program tells it. A window the program draws itself, with `std.gpu` (14.24) or `present` (14.22.5), is one picture to it. So the program tells it what is in the window: a tree of nodes, each a part a person can read or use, such as a button, a text field or a label. The screen reader asks for an action on a node, such as a click, and the program does it.

| Method | Gives |
|---|---|
| `win.set_accessibility(tree: [AccessNode])` | Gives the window's whole tree. The first node is its root |
| `win.update_accessibility(nodes: [AccessNode])` | Changes the tree: each node given takes the place of the node with its `id`, or is new |
| `win.accessibility() -> [AccessNode]` | The tree as the window keeps it now: each node before its children, in the order of `children` |

Each needs `Window`.

`AccessNode` is a record:

| Field | Meaning |
|---|---|
| `id: Int` | The node's own number in the window's tree: 0 or more, and below 2⁵³ |
| `role: AccessRole` | What the part is |
| `name: String = ""` | What a screen reader calls it: a button's label, a text field's label |
| `value: String = ""` | What it holds: a text field's text, a slider's `40 %` |
| `states: [AccessState] = []` | What is true of it now |
| `children: [Int] = []` | The `id`s of the nodes inside it, in the order a person reads them |
| `bounds: (x: Float, y: Float, width: Float, height: Float) = (x: 0.0, y: 0.0, width: 0.0, height: 0.0)` | Where it is, in pixels from the window's top left, as `set_caret` (14.22.2) takes it; a screen reader draws its frame there |

`AccessRole` is a union: `Window`, `Group`, `Dialog`, `Button`, `CheckBox`, `RadioButton`, `Switch`, `Link`, `TextInput` (one line), `TextArea` (many lines), `Label`, `Heading`, `Image`, `List`, `ListItem`, `ComboBox`, `Slider`, `ProgressBar`, `Menu`, `MenuItem`, `TabList`, `Tab` and `Toolbar`. `Group` holds other parts and is read as one, as a panel or a form is.

`AccessState` is a union:

| `AccessState` | The part |
|---|---|
| `Focused` | Has the keyboard |
| `Disabled` | Can't be used now |
| `Checked` | Is checked or on: a check box, a radio button, a switch |
| `Mixed` | Is partly checked: a check box over others, some of them checked |
| `Selected` | Is the chosen one: a list's item, a tab |
| `Expanded` | Is open: a menu, a combo box's list |
| `Collapsed` | Can be opened, and is closed |
| `ReadOnly` | Shows text a person can read but not change |
| `Required` | Must be filled in |

A screen reader's action comes as an event:

| `Event` | When |
|---|---|
| `AccessAction(id: Int, action: String)` | A screen reader asks for `action` on the node `id`, for the person |

`action` is one of these:

| `action` | The program | Offered on |
|---|---|---|
| `Click` | Does what a click on the part does | `Button`, `CheckBox`, `RadioButton`, `Switch`, `Link`, `ListItem`, `ComboBox`, `MenuItem` and `Tab` |
| `Focus` | Gives the part the keyboard | The same, `TextInput`, `TextArea` and `Slider` |
| `Increment`, `Decrement` | Moves the value one step up or down | `Slider` |
| `Expand`, `Collapse` | Opens or closes the part | A node that is `Collapsed`, or `Expanded` |

A `Disabled` node is offered none.

```kavach
/// The notes window, as a screen reader reads it: a heading, the note
/// being written, and a Save button.
fn tell_screen_readers(win: AppWindow, note: String) uses Window {
    win.set_accessibility([
        AccessNode(id: 1, role: AccessRole.Window, name: "Notes", children: [2, 3, 4]),
        AccessNode(id: 2, role: AccessRole.Heading, name: "Today", bounds: (x: 16.0, y: 16.0, width: 300.0, height: 32.0)),
        AccessNode(id: 3, role: AccessRole.TextArea, name: "Note", value: note, states: [AccessState.Focused], bounds: (x: 16.0, y: 56.0, width: 600.0, height: 400.0)),
        AccessNode(id: 4, role: AccessRole.Button, name: "Save", bounds: (x: 536.0, y: 472.0, width: 80.0, height: 32.0)),
    ])
}
```

The program answers an action as it answers a click, then tells what changed. Only the changed nodes are given again:

```kavach
for e in win.events() {
    match e {
        Event.AccessAction(id, action) => if id == 4 and action == "Click" {
            save(note)
            win.update_accessibility([AccessNode(id: 4, role: AccessRole.Button, name: "Saved", states: [AccessState.Disabled], bounds: (x: 536.0, y: 472.0, width: 80.0, height: 32.0))])
        },
        _ => {}
    }
}
```

- **The tree.** The first node of `set_accessibility` is the root: usually the window itself, `AccessRole.Window`, with the window's title as its name. Each `id` is in the list once. Each child names a node of the tree, and is the child of only one node; the root is the child of none. A tree that breaks one of these rules is a panic, which names the node. Nodes the root doesn't reach are left out.
- **Changes.** `update_accessibility` gives a node whole: every field, not only the one that changed. To add a node, give it and its parent, with the new child in the parent's `children`. To take a node away, give its parent without it: the node and the nodes inside it are left out. The changed tree is checked as a whole tree is. `update_accessibility` before `set_accessibility` is a panic. `set_accessibility` again gives a new tree.
- **The keyboard.** One node of each call at most is `Focused`; two are a panic. A node given `Focused` takes it from the node that had it. With no node `Focused`, the root has the keyboard.
- `AccessAction` comes without `listen_input()`, as a screen reader acts for a person who chose it. The program checks the node and the action, as it checks a click: a screen reader may ask for an action on a node that changed meanwhile.
- `Checked` and `Mixed` on a `CheckBox`, `RadioButton` or `Switch` that has neither mean it is off. `value` is text, read as it is: a `Slider` or `ProgressBar` says its number in it.
- On a closed window, `set_accessibility` and `update_accessibility` do nothing, and `accessibility()` gives `[]`.
- **What each system gives.** The tree goes to the system through AccessKit ([decision 0204](../../../decisions/0204-accessibility-through-accesskit.md)): UI Automation on Windows, AT-SPI on Linux, the accessibility API of AppKit on macOS.
  - **Windows:** UI Automation is given the tree, so Narrator, NVDA and other screen readers read it and act in it, and their actions come as `AccessAction`. A screen reader that starts later is given the tree the window keeps then. Before `set_accessibility`, a screen reader sees the window with nothing in it.
  - **Linux and macOS:** for now the tree is kept and checked, but no screen reader reads it yet, and no `AccessAction` comes.
- `window.access_id`, `access_numbers_id` and `access_texts_id` are what the methods are built on, by the window's number.
- Under `kavach test`, the fake window (11.5) keeps the tree and checks it, as a real one does. `AccessAction`s come only when a `test` block scripts them (11.8): no generated event is one.

```kavach
test "the Save button is clicked by a screen reader" uses Window with Window = fake(events: [Event.AccessAction(id: 4, action: "Click")]) {
    const win = try window.open("Notes", 640, 520)
    tell_screen_readers(win, "milk")
    assert win.events() == [Event.AccessAction(id: 4, action: "Click")]
    assert win.accessibility().len() == 4
}
```
