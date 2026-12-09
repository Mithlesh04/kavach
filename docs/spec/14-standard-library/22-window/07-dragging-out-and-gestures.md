# 14.22.7 Dragging out and gestures

## Dragging data out of a window

A person can drag files and text out of a window: a file from a list onto a folder, a picture into a mail, selected text into another editor. The drop side, files dragged onto a window, is `FileDropped` (14.22.3). This is the other side: the program hands what is dragged to the system, which drags it to wherever the person lets go.

| Method | Gives |
|---|---|
| `win.start_drag_out(files: [String] = [], text: String = "") -> DragOutcome` | Starts the system's drag of `files`, `text` or both out of the window, waits until the person drops it or gives up, and says how it ended |

`DragOutcome` is a union:

| `DragOutcome` | The drag |
|---|---|
| `Copied` | Was dropped, and the program that took it made a copy |
| `Moved` | Was dropped, and the program that took it moved the text: the program removes its own, as a cut does |
| `Cancelled` | Was given up, dropped where nothing takes it, or never started |
| `Unavailable` | Can't be made here: this system's drag out isn't built yet |

A drag starts as the left button goes down and the pointer moves a little, so a click stays a click:

```kavach
/// The left button went down on the row of `path`, and the pointer
/// moved 4 pixels or more while it is held: the person drags the file
/// out, to a folder or another program.
fn row_dragged(win: AppWindow, path: String) uses Window, Console {
    match win.start_drag_out(files: [path]) {
        DragOutcome.Copied => print(`{path} copied`),
        DragOutcome.Unavailable => print("drag the file from its folder instead"),
        _ => {}
    }
}
```

Text a person selected is dragged the same way, and is removed when it was moved:

```kavach
match win.start_drag_out(text: editor.selected()) {
    DragOutcome.Moved => editor.delete_selection(),
    _ => {}
}
```

- **Call it while the left button is held**, after its `MouseButton` event came, as `start_drag()` (14.22.3). The system follows the pointer from there. Called with no mouse button held, nothing starts, and it gives `Cancelled`.
- `files` are paths. A relative one is taken from the program's current folder, as the system needs full paths. The files aren't read or checked: the program that takes them reads them with its own rights.
- With both, the program the person drops on takes what it understands: a file manager the files, an editor the text.
- **Files are only copied:** the drag offers a copy of them, never a move, so a file manager never takes away a file the program keeps. Text may be copied or moved: the program dropped on, and the keys the person holds, choose, as in any drag on that system. Text dragged with files is only copied too, as one drag offers one choice for all it holds.
- The calling task waits until the drag ends. The window's events that come meanwhile are kept, and `events()` gives them after it. On Windows, a picture given to `present` (14.22.5) meanwhile shows when the drag ends.
- With no files and no text, or on a closed window, nothing starts, and it gives `Cancelled`.
- It needs `Window`, as `start_drag()` does. The person carries what is dragged to the other program themselves, as they do a dropped file (14.22.3).
- **Windows** has it, through the system's own drag ([decision 0203](../../../decisions/0203-ole-drag-out-on-windows.md)). **Linux** and **macOS** give `Unavailable` for now.
- `window.drag_out_id` is what it is built on, by the window's number.
- Under `kavach test`, the fake window (11.5) gives `Cancelled`, as no one drops: a test never drags to the machine's other programs.

## Pinch and rotate

Two fingers on a touchpad pinch to zoom and turn to rotate, as on a picture or a map. Each comes as an `Event` (14.22):

| `Event` | When |
|---|---|
| `Pinch(scale: Float, phase: String)` | Two fingers moved apart or together. Multiply the zoom by `scale`: above 1 the fingers moved apart (zoom in), below 1 together (zoom out) |
| `Rotate(degrees: Float, phase: String)` | Two fingers turned by `degrees` since the last `Rotate`: above 0 is anticlockwise, as the person sees it |

`phase` is `Began`, `Moved`, `Ended` or `Cancelled`, as a touchpad's `Wheel` and a `Touch` give it. Each event says only how much changed since the one before, so a program keeps its own zoom and turn:

```kavach
type View {
    zoom: Float = 1.0
    turn: Float = 0.0
}

/// The map's view after `e`: two fingers zoom and turn it.
fn followed(view: View, e: Event) -> View {
    match e {
        Event.Pinch(scale, _) => view with { zoom: view.zoom * scale },
        Event.Rotate(degrees, _) => view with { turn: view.turn + degrees },
        _ => view,
    }
}
```

- They come only after `listen_input()`, as the other input events do, and need `Input` to listen.
- **macOS** sends both. **Windows** sends neither: a touchpad's pinch comes as `Wheel` with `modifiers.ctrl` true, as Windows makes it for every program, so a program that zooms on Ctrl+wheel zooms on a pinch too. **Linux** sends neither yet.
- Under `kavach test`, the fake window (11.5) doesn't generate them; a `test` block gives them with `with Window = fake(events: [...])` (11.8).
