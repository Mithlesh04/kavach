# 14.30 std.app

What a desktop program or game needs from the system it runs on ([decision 0118](../../decisions/0118-app-folders-crash-reports-and-dialogs.md)): its own folders for saves, settings and caches, the folder it runs from, a report when it crashes, the system's dialogs, the person's languages and region, keeping the screen awake, opening a link or file with the program the person chose for it, showing a notification ([decision 0199](../../decisions/0199-notifications-by-hand.md)), the secrets kept in the system's secret store, and an icon in the system's tray.

```kavach
use std.app
use std.fs

fn main() ! Error uses Fs, Window {
    const saves = try app.data_dir("Skyfall")
    try app.crash_reports(saves + "/crashes")
    const file = app.open_file("Load a level") ?? ""
    if not file.is_empty() and app.confirm("Load", `Load {file}?`) {
        try fs.copy(file, saves + "/level.txt")
    }
}
```

**Folders.** Each is the folder of the program called `name` (one plain folder name, below), made with its parents if missing. They make a folder, so they need `Fs.write`.

| Function | Gives |
|---|---|
| `app.data_dir(name) -> String ! AppError` | Where the program keeps its data, as saves: `%APPDATA%\name` on Windows, `$XDG_DATA_HOME/name` or `~/.local/share/name` on Linux, `~/Library/Application Support/name` on macOS |
| `app.config_dir(name) -> String ! AppError` | Where it keeps its settings: `%APPDATA%\name`, `$XDG_CONFIG_HOME/name` or `~/.config/name`, `~/Library/Application Support/name` |
| `app.cache_dir(name) -> String ! AppError` | Where it keeps what it can make again, which the system may clear: `%LOCALAPPDATA%\name\cache`, `$XDG_CACHE_HOME/name` or `~/.cache/name`, `~/Library/Caches/name` |

The folders are made if missing. On Linux and macOS they are made readable by their user alone (`0700`), as the XDG Base Directory spec asks, so others on the machine can't read a program's saves and settings. A relative `XDG_DATA_HOME`, `XDG_CONFIG_HOME` or `XDG_CACHE_HOME` is ignored, as that spec says.

**The program's own folder.** `app.folder() -> String` gives the folder the running program comes from, so it finds the files shipped beside it: a game's `content/` folder, a library it loads. For a built program it is the folder its executable is in. Under `kavach run`, `kavach run --native` and `kavach test` it is the program's package root, the folder with its `kavach.toml`, or a lone file's own folder, where embedded files are read from (10.16). It is absolute, with no separator at its end. It reads no file and makes none, and needs `Env`, as the program's arguments do (14.6).

```kavach
use std.app
use std.fs

fn level(n: Int) -> String ! FsError uses Env, Fs.read {
    try fs.read_text(`{app.folder()}/content/level-{n}.txt`)
}
```

**Crash reports.** `app.crash_reports(folder) ! AppError` makes the folder, and from then on a panic that ends the program (5.8) also writes a report into it: a file `crash-<time>.txt` with the message, where it happened, the functions that were running, the program, Kavach's version, the system and the time. It needs `Fs.write`.

The functions are listed innermost first, each with where it is defined, after the line that panicked:

```
panic: index 5 is out of range: the list has 2 items
  at shop.kav:14
  in price_of (shop.kav:12)
  in total (shop.kav:7)
  in main (shop.kav:2)
program: shop
kavach: 1.0.0
system: linux x86_64
time: 1794950605 (seconds since 1970, UTC)
```

The program is named by its main file without `.kav`, as `cli.parse`'s usage names it (14.6): `shop` for `shop.kav`, under `kavach run`, `kavach run --native` and in a built program alike, never `kavach` or the path of the executable.

A built program finds them by walking its stack with the system's unwinder and a table of its functions that `kavach build` writes ([decision 0118](../../decisions/0118-app-folders-crash-reports-and-dialogs.md)), so they cost nothing until a panic. A function the compiler inlined into its caller has no frame of its own, so it isn't listed.

**Dialogs.** Each shows the system's own dialog and waits for the person. They show a window, so they need `Window`.

| Function | Gives |
|---|---|
| `app.open_file(title, filters: [Filter] = []) -> String?` | The file the person chose, or `none` when they cancelled |
| `app.save_file(title, name, filters: [Filter] = []) -> String?` | Where the person chose to save, starting from the file name `name`, or `none` |
| `app.pick_folder(title) -> String?` | The folder the person chose, or `none` |
| `app.message(title, text)` | Shows `text` with an OK button |
| `app.confirm(title, text) -> Bool` | Asks `text` with Yes and No buttons: whether they chose Yes |

**File types.** A `Filter(name: String, extensions: [String])` names a kind of file and its extensions, without the dot: `Filter(name: "Images", extensions: ["png", "jpg"])`. Given filters, the open and save dialogs list them in order, the first chosen at first, and show only the files of the chosen one. With none, they show every file.

```kavach
const images = Filter(name: "Images", extensions: ["png", "jpg"])
const photo = app.open_file("Choose a photo", filters: [images])
```

- `AppError` is `Unavailable(reason: String)`: the system gives no such folder (no home folder, as for some services), or it can't be made; for `app.open`, the link or file can't be opened (below). A `name` must be one plain folder name, the same on every system: one that is empty, `.` or `..`, or holds `/`, `\` or `:`, is `Unavailable` too, so `app.data_dir("../saves")` and `app.data_dir("D:saves")` fail.
- A dialog gives a path the person chose; reading or writing it still needs `Fs` (8.1).
- A dialog waits as a file call on the runtime's pool does (9.7): only the task that shows it waits. The program's other tasks go on while it is open, and its windows keep drawing and getting events.
- On a machine with no screen a dialog gives `none`, or `false` for `confirm`.
- On the fake file system (11.5; `with Fs = fake` in a `test` block, 11.8), a folder is the path `/fake/data/name` (or `config`, `cache`) and none is made, a `name` that isn't one plain folder name is `Unavailable` as above, and `crash_reports` writes nothing.
- Under `kavach test`, with `Window` faked (11.5), a dialog shows nothing and the person cancels: `none`, or `false` for `confirm`.

**Languages and region.** What the person chose for their desktop, so a program can show its text in their language. They need `System`: together with the machine's other details they help tell people apart (8.1).

| Function | Gives |
|---|---|
| `app.languages() -> [String]` | The languages the person reads, most preferred first, as BCP 47 tags: `["fr-FR", "en-GB", "en"]`; `[]` where the system doesn't say |
| `app.region() -> String` | The region whose formats the person chose for dates, numbers and the first day of the week: a two-letter country code (`FR`, `DE`) or a three-digit area of UN M.49 (`419`, Latin America); `""` where the system doesn't say |

```kavach
use std.app

fn greeting() -> String uses System {
    const first = app.languages().get(0) ?? "en"
    if first.starts_with("fr") { "Bonjour" } else { "Hello" }
}
```

| System | Languages | Region |
|---|---|---|
| Windows | The display languages, in the person's order | That of the "Regional format" |
| Linux, macOS | `LANGUAGE`, a list split by `:`, then the first of `LC_ALL`, `LC_MESSAGES` and `LANG` that is set | That of the first of `LC_ALL`, `LC_TIME` and `LANG` that is set, else of the first language that has one |

- A POSIX locale is read as a tag: `en_GB.UTF-8` is `en-GB`, and its character set and `@` variant are left out. `C` and `POSIX` name no language. As in GNU gettext, `LANGUAGE` counts only when the locale is a language's.
- A tag appears once, at its first place.
- Writing dates, numbers and money as a region does is left to packages: these give only what the person chose.
- Under `kavach test`, with `System` faked (11.5, 11.8), the languages are `["en-US"]` and the region is `US`.

**Keeping the screen awake.** While a video plays or a slide show runs, nobody touches the keyboard or the mouse, so the system would dim the screen, turn it off or put the machine to sleep. `app.keep_awake(true)` asks it not to, until `app.keep_awake(false)` or the program's end. It needs `Window`: it is about what the screen shows.

```kavach
use std.app
use std.time

fn show_slides(count: Int) uses Window, Clock {
    app.keep_awake(true)
    for _ in 0..count {
        time.sleep(10.seconds)
    }
    app.keep_awake(false)
}
```

- The screen stays lit and the machine awake. Nothing else changes: the person can still lock the screen, close a laptop's lid or choose sleep, and no setting is changed.
- The last call wins. Calls are not counted, so one `keep_awake(false)` undoes two `keep_awake(true)`, and `keep_awake(false)` when it is off does nothing.
- It gives nothing and never fails: where the system can't keep the screen awake, the call does nothing.
- Under `kavach test`, with `Window` faked (11.5), it does nothing.

| System | How |
|---|---|
| Windows | `SetThreadExecutionState` with the display and the system required. A request belongs to the thread that made it, and a task may move between threads, so one thread of the runtime's own makes every request |
| Linux | Nothing yet. The desktop portal's `Inhibit` (`org.freedesktop.portal.Inhibit`, for idle) comes with D-Bus |
| macOS | Nothing yet |

**Opening with the system's program.** `app.open(target) ! AppError` hands a link or a file to the program the person chose for it: a web page to their browser, a `mailto:` link to their mail program, a PDF to their PDF reader. It needs `Process`, as it starts another program (14.23), and opening a program's file runs that program.

```kavach
use std.app

fn show_help() ! AppError uses Process {
    try app.open("https://kavachlang.com/docs")
}
```

- `target` is a link whose scheme is `http`, `https` or `mailto`, in any case (`HTTPS:`), or the path of a file or folder, relative to the folder the program runs in. Any other scheme fails, as a scheme can start any program installed for it: `app.open("ftp://example.com")` fails with ``Unavailable(reason: "`ftp:` isn't opened: only http, https, mailto and files are")``. A `file:` link is refused too: a file is given by its path.
- A scheme is a letter, then letters, digits, `+`, `-` and `.`, then `:`. One letter alone is a Windows drive, so `C:\notes.txt` is a path. A file whose name looks like a link, as `notes:1`, is written `./notes:1`.
- An empty target fails with `Unavailable`.
- Inside a function that allows only some programs (`uses Process("git")`, 14.23), it fails with `Unavailable`, its reason naming `Process`: the system's program may be any.
- It gives back once the system was asked. It doesn't wait for the program, nor say whether the program opened the file. Windows asks its shell (`ShellExecuteW`), which fails with `Unavailable` when there is no such file or no program opens its kind; Linux starts `xdg-open` and macOS `open`, which fail only when they are missing.
- Under `kavach test` nothing is opened: `app.open` checks its target as above, then gives back as if the system had opened it. A `test` block given `Process` opens nothing either.

**Notifications.** `app.notify(title, text) ! AppError` shows a short message among the system's notifications, as a chat program says a message came or a long job says it is done. The person sees it even when the program's window is hidden or behind others. It needs `Window`: it shows something on the screen.

```kavach
use std.app

fn exported(file: String) uses Window {
    app.notify("Export done", `Saved {file}`) catch _ => app.message("Export done", `Saved {file}`)
}
```

- `title` is the first line, in bold where the system shows it so, and `text` the lines under it. Both are plain text: a `<` or `&` is shown as it is, never read as markup. Control characters other than tabs and line breaks are left out.
- It gives back once the system has the notification. It doesn't wait for the person, nor say whether they saw it: when they turned off the program's notifications, or chose "do not disturb", they see nothing, and the call still succeeds.
- It fails with `Unavailable` where the system can't show notifications: where they aren't built yet (below), or when the system refuses.
- Clicking a notification, buttons, pictures, sounds, and changing or removing one already shown are not part of it.
- Under `kavach test`, with `Window` faked (11.5, 11.8), it shows nothing, records nothing and succeeds.

| System | How |
|---|---|
| Windows | A toast, through WinRT's `ToastNotificationManager`, from a thread of its own. Windows shows a program's toasts only under a name registered for it, so the first notification writes one key for the person: `HKEY_CURRENT_USER\Software\Classes\AppUserModelId\Kavach.<name>`, whose `DisplayName` is `<name>`, the executable's file name without `.exe` (`kavach` under `kavach run`) |
| Linux | Not built yet: it fails with `Unavailable`. It will send `Notify` to `org.freedesktop.Notifications` on the session's D-Bus |
| macOS | Not built yet: it fails with `Unavailable` |

**The system's secret store.** A password, token or key a program keeps for the person belongs in the store the system keeps for them, locked with their login, not in a file of the program's. These need `Keychain` (8.1): what a person keeps there is private ([decision 0202](../../decisions/0202-keychain-capability.md)).

```kavach
use std.app

fn remember(secret token: String) ! AppError uses Keychain {
    try app.secret_set("Skyfall", "alice@example.com", token)
}

fn saved_token() -> secret String? ! AppError uses Keychain {
    try app.secret_get("Skyfall", "alice@example.com")
}
```

| Function | Does |
|---|---|
| `app.secret_get(service, name) -> secret String? ! AppError` | The value kept under `service` and `name`, a secret (8.7); `none` when nothing is kept there |
| `app.secret_set(service, name, secret value) ! AppError` | Keeps `value` under `service` and `name`, in place of what was there |
| `app.secret_remove(service, name) ! AppError` | Removes what is kept there; when nothing is, it does nothing |

- `service` names the program or the site the value is for (`Skyfall`, `api.example.com`), and `name` whose it is: a user name, an e-mail address, `token`. Neither may be empty or hold a NUL, and `service` holds no `/`. A `value` is text of at most 2,560 bytes in UTF-8, Windows' limit, kept on every system so a program works alike everywhere. Anything else fails with `Unavailable`, before the store is asked: `app.secret_set("a/b", "token", t)` fails.
- `value` is a `secret` parameter, and the value given back is a secret, so neither reaches `print` or a log unseen (8.7).
- The store is the person's: their other programs may read what is kept there, other people on the machine can't. Kavach keeps no copy.
- When the store is missing or locked, or the person refused, the call fails with `AppError.Unavailable(reason)`.
- Under `kavach test` (11.5, 11.8) the store is a fake in memory, empty at the start of each generated case and `test` block: nothing is read from the machine's store or written to it.

| System | Where |
|---|---|
| Windows | Credential Manager: a generic credential named `service/name`, with `name` as its user, kept for this user on this machine (`CredWriteW`, `CredReadW`, `CredDeleteW`); the value as its UTF-8 bytes |
| Linux | Not built yet: the Secret Service (`org.freedesktop.secrets`, which GNOME Keyring and KWallet give) comes with D-Bus. Until then each call fails with `Unavailable` |
| macOS | Not built yet: each call fails with `Unavailable` |

**A tray icon.** A program that works in the background, as a chat program or a sync tool, shows a small icon in the system's tray (on Windows the notification area, beside the clock), so the person can reach it while its window is closed. `app.tray(icon, tooltip)` shows one, and `tray.events(send)` puts each click on it into `send`, the sending end of a channel (9.4), as `system.events` gives the machine's changes (14.25). Both need `Window`: the icon is on the screen ([decision 0205](../../decisions/0205-tray-icon-by-hand.md)).

```kavach
use std.app
use std.fs
use std.image

fn main() ! Error uses Fs, Window, Console {
    const icon = try image.decode(try fs.read_bytes("tray.png"))
    const tray = try app.tray(icon, "Skyfall: syncing")
    const (send, clicks) = Channel<TrayEvent>(capacity: 8)
    spawn tray.events(send)
    for click in clicks {
        match click {
            TrayEvent.Clicked => print("show the window"),
            TrayEvent.DoubleClicked => print("open the inbox"),
            TrayEvent.RightClicked => print("show the menu"),
        }
    }
}
```

| Function | Does |
|---|---|
| `app.tray(icon: Image, tooltip: String) -> Tray ! AppError` | Shows `icon` (14.29) in the tray, and `tooltip` when the pointer rests on it, until the `Tray` drops |
| `tray.events(send: Sender<TrayEvent>)` | Puts each click on the icon into `send`, in order, until its task is cancelled |

| `TrayEvent` | Means |
|---|---|
| `Clicked` | The person clicked the icon with the main button, or chose it with the keyboard and pressed Enter or Space |
| `DoubleClicked` | They clicked it twice quickly: the first click gives a `Clicked` before it, the second nothing more |
| `RightClicked` | They clicked it with the other button, or pressed the menu key on it: where a program shows its menu |

- The icon is at most 256 by 256 pixels. The system scales it to the tray's size (16 pixels on Windows at 100 % scale, more on screens with a larger scale), so a square picture of 32 or 64 pixels looks sharp. Its opacity is kept. A larger one fails with `Unavailable` before the system is asked: ``Unavailable(reason: "a tray icon is at most 256 by 256 pixels")``.
- `tooltip` is plain text. Windows shows at most 127 UTF-16 units of it, so a longer one is cut there, never inside a character. A NUL character ends it.
- The icon stays while its `Tray` lives, and goes when the `Tray` drops (6.1). A program may show several, each with a `Tray` of its own. A program ended without its `drop`s (5.8: `cli.exit`, Ctrl+C) leaves its icon until the person's pointer passes over it, when Windows removes it.
- Call `events` once for each tray: a click goes to one call only. While `send` is full, `put` waits (9.4), and the clicks wait in order; none is lost.
- When the system's tray starts again (on Windows, when Explorer restarts), the icon is shown again.
- Changing the icon or the tooltip of a tray shown, a menu of its own, and balloon messages are not part of it (see the open questions).
- Under `kavach test`, with `Window` faked (11.5, 11.8), nothing is shown: `app.tray` checks its icon as above, then gives a `Tray`, whose `events` gives the clicks the test scripted with `with Window = fake(tray: [...])`, then closes `send` and returns. A generated case scripts none, so `send` closes at once.

```kavach
test "a click on the tray icon is heard" uses Window with Window = fake(tray: [TrayEvent.Clicked, TrayEvent.RightClicked]) {
    const icon = Image(width: 1, height: 1, pixels: [0, 0, 0, 255])
    const tray = app.tray(icon, "Skyfall") catch e => panic(`{e}`)
    const (send, clicks) = Channel<TrayEvent>(capacity: 4)
    spawn tray.events(send)
    assert clicks.take() == Taken.Item(value: TrayEvent.Clicked)
    assert clicks.take() == Taken.Item(value: TrayEvent.RightClicked)
    assert clicks.take() == Taken.Closed
}
```

| System | How |
|---|---|
| Windows | `Shell_NotifyIconW` in the notification area. One thread of the runtime's own holds a window that is never shown, which hears every tray's clicks and Explorer's restart |
| Linux | Not built yet: `app.tray` fails with `Unavailable`. It will offer a StatusNotifierItem on the session's D-Bus, which KDE shows, and GNOME with its AppIndicator extension |
| macOS | Not built yet: `app.tray` fails with `Unavailable` (`NSStatusItem`) |

## Open questions

- The line of each call in the list, which needs line tables (debug info) in built programs.
- The program's name in a crash report is its main file's name, as the usage of `cli.parse` gives it (a maintainer chose this, 2026-11-29), so a project's report says `main`. Still open: whether a project's report names its package (10.4) instead, which would say more.
- A maintainer accepted these as built (`app.languages()` and `app.region()`, 2026-12-08): they need `System`; the region on Linux comes from `LC_TIME` before `LANG`, as a desktop's "Formats" setting sets it, and from the languages last; nothing is given where the system doesn't say (`[]`, `""`) rather than a guess such as `en-US`; and the `@` variant of a POSIX locale (`sr_RS@latin`) is dropped, not turned into a script subtag (`sr-Latn-RS`).
- macOS keeps the person's languages and region in its own settings, which a program started from the Finder sees only there, not in `LANG`. Reading them (`CFLocale`) is not built yet, so such a program gets `[]` and `""`.
- For a maintainer's review (`app.keep_awake`, 2026-12-08): it needs `Window`, not `System` or a capability of its own, as it is about the screen; it keeps the machine awake as well as the screen, with no form for the machine alone (a music player might want that); calls are not counted, so the last one wins; and it gives no error where the system can't do it.
- Keeping the screen awake on Linux waits for D-Bus and the desktop portal, and on macOS for an IOKit power assertion.
- For a maintainer's review (`app.open`, built 2026-12-08): only `http`, `https` and `mailto` links and paths are handed on, and `file:` links are refused, as other schemes can start any installed program; its errors are `AppError.Unavailable`, with no variant of their own; inside a narrowed `Process("name")` it fails, as the system's program may be any; it doesn't wait for the program, so on Linux and macOS a file the program can't find isn't reported, while Windows' shell reports it; under `kavach test` it opens nothing and succeeds, even in a `test` block given `Process`, as `system.act` changes nothing there (14.25).
- For a maintainer's review (`app.notify`, 2026-12-08): it needs `Window`, not a capability of its own; unlike `keep_awake` it can fail (`AppError.Unavailable`), so a program can fall back to a dialog; it takes only a title and text; on Windows the first notification writes one key under `HKEY_CURRENT_USER`, named after the executable, which stays after the program is removed, and under `kavach run` the name is `kavach`; Linux and macOS fail until they are built.
- Notifications on Linux wait for D-Bus (`org.freedesktop.Notifications`), and on macOS for `UNUserNotificationCenter`, which needs a signed bundle.
- For a maintainer's review (the secret store, 2026-12-08): `service` may not hold `/`, as Windows keys a credential by one name, `service/name`; a value is UTF-8 and at most 2,560 bytes everywhere; removing what isn't there does nothing; a Windows credential is kept on this machine only, not carried to others with a roaming profile; a value another program kept that isn't UTF-8 fails with `Unavailable`.
- The secret store on Linux waits for D-Bus (the Secret Service), and on macOS for the Keychain's calls.
- For a maintainer's review (the tray icon, 2026-12-09): it needs `Window`, not a capability of its own; it is made by hand on Windows, with no crate ([decision 0205](../../decisions/0205-tray-icon-by-hand.md)); there are three clicks, `Clicked`, `DoubleClicked` and `RightClicked`, with no place on the screen; a double click gives a `Clicked` first; an icon is at most 256 by 256 pixels; a long tooltip is cut, not refused; the icon goes when its `Tray` drops; under the fake `Window` a test scripts its clicks with `fake(tray: [...])`.
- A tray icon's own menu, shown at a right click (with the window menus' items, 14.22), changing a tray's icon and tooltip while it shows, and its balloon messages.
- The tray on Linux waits for D-Bus's StatusNotifierItem, and on macOS for `NSStatusItem`.
- For a maintainer's review (`app.folder()`, 2026-12-10): it needs `Env`, not `Fs.read`, as the program's arguments do; under `kavach run` it is the package's root, not the main file's folder (`src/`), so a project finds `content/` in the same place before and after it is built and shipped; in a macOS app (10.17) it is `Contents/MacOS`, so shipped files are at `../Resources` from it; on Linux a link to the executable is followed to the file itself; where the system can't say where the executable is, it is the working folder.
