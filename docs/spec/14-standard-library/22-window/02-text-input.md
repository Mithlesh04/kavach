# 14.22.2 Text input

A text box needs more than a game: what each key means, keys that repeat, which modifiers are held, clicks counted, and the text an input method composes before it is typed. They all come in the one `Event` stream; a program that doesn't read a field leaves it.

```kavach
fn edit(box: TextBox, e: Event) -> TextBox {
    match e {
        Event.Key(_, true, "Backspace", _, _) => box.delete_back(),
        Event.Key(_, true, "z", _, m) if m.ctrl => box.undo(),
        Event.Text(text) => box.insert(text),
        Event.Composing(text, from, to) => box.composing(text, from, to),
        Event.MouseButton(0, true, 2, _) => box.select_word(),
        _ => box,
    }
}
```

- **Names and places.** `key` stays the key's place, for games and shortcuts by place; `name` is what the layout makes of it, for shortcuts by letter (Ctrl+Z is the key named `z`, wherever a layout puts it). Typed text comes as `Text`, not from `name`: a dead key, an input method, or Shift with another key all change what is typed.
- **Repeats.** A key held down gives `Key` events with `repeat` true at the system's repeat rate, with no `Key` up between them, and a `Text` each time when it types.
- **Clicks.** A press of the same button within the system's double-click time and distance of the last press makes `clicks` one more; otherwise it is 1. Its release has the same `clicks`. The time and distance are the person's setting, `double_click_ms` and `double_click_distance` of `window.preferences()` (14.22.4): 500 ms and 4 pixels where the system doesn't say. The distance counts across and down apart, in the window's pixels.
- **Input methods.** Chinese, Japanese, Korean and many other languages are typed through an input method: a person types keys, picks from a list, and only then is text typed. `win.set_text_input(true)` turns them on for the window, when a text box has the focus; `set_text_input(false)` when none has, so a game's keys go to the game. While they compose, `Composing` events say what to show; `Text` gives what was typed in the end. `win.set_caret(x, y, width, height)` says where the caret is, so the input method shows its list beside it, and is said again when the caret moves.
