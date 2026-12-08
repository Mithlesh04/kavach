# 0198. D-Bus on Linux through `zbus`

- **Status:** Accepted (the coordinator chose, 2026-12-09, following the maintainer's AccessKit choice; for review)
- **Date:** 2026-12-09
- **Changes:** spec 14.22.4 (the Linux line); amends [decision 0155](0155-desktop-preferences.md), which left the desktop portal for later

## Context

On Linux, desktop services are reached over D-Bus, a message bus on a Unix socket. `window.preferences()` reads only GTK's `settings.ini` today ([decision 0155](0155-desktop-preferences.md)), so GNOME's dark style and KDE's accent colour are missed where that file isn't written. The XDG desktop portal's `org.freedesktop.portal.Settings` gives them on every desktop: `color-scheme`, `accent-color`, `contrast` and `reduced-motion` in the `org.freedesktop.appearance` namespace.

More of the UI framework's asks (to-do step 7 item 2, ask 16) wait for D-Bus on Linux: notifications (`org.freedesktop.Notifications`), sleep and session events (logind's signals), keeping the screen awake (the portal's `Inhibit`), the secret store (the Secret Service), and accessibility, as AccessKit's Linux adapter speaks AT-SPI over D-Bus.

## Options

1. **`zbus` 5, its blocking API, with `async-io`** (no `tokio`). Pure Rust, the D-Bus library most Rust programs use; `accesskit_unix` 0.24 depends on `zbus` 5.19 with `async-io`, so accessibility (task T-UI-19) brings it anyway. Each connection runs a small executor on one thread of its own; the program's tasks never see it. Cost: 38 new crates in the lock file, 33 of them built on Linux (`zvariant`, `zbus_names`, `async-io`, `async-executor`, `blocking`, `event-listener`, `enumflags2`, `serde_repr`, …), more build time, and a larger program where preferences are read (both to measure when it is built). It covers everything above: method calls, signals, any type of value, serving an object (which the tests need).
2. **`zbus` 6.** Newer, a smaller default tree, but `accesskit_unix` still uses 5, so both would be built. Not now; moving to 6 together with AccessKit later is one line.
3. **A small client written by hand** in `runtime/process`, over the Unix socket `std` already gives: the `EXTERNAL` login, the message format, one method call and its reply. About 300 lines for the four settings, with no new crate. But each later service needs more of the format (dictionaries of variants for notifications, signals and match rules for logind, sessions for the Secret Service), the tests need the serving side too, and AccessKit brings `zbus` all the same. Two D-Bus codes in one program, one of them ours to keep correct.
4. **`dbus` (the C library `libdbus` through `dbus-rs`).** A C library to find at build and run time; rejected, as the runtime links no C libraries the system may lack.

## Decision

Option 1:

- `zbus = { version = "5.19", default-features = false, features = ["async-io", "blocking-api"] }`, a dependency of `runtime/process` on Linux only (`[target.'cfg(target_os = "linux")'.dependencies]`). Windows and macOS builds don't get it.
- **Only the blocking API**, in a new `runtime/process/src/portal.rs`. No async runtime is started for the program: the one thread is `zbus`'s own.
- **`window.preferences()` on Linux** reads the portal first: one `ReadAll` call for the `org.freedesktop.appearance` namespace (there in every version of the portal), waiting at most half a second. A new connection is made for each read, as reads are rare (when the theme changes or a window gets the keyboard back). A key the portal doesn't give or gives as "no preference", and every key with no session bus or no portal, falls back to GTK's settings, as today. The caret and the double click still come from GTK's settings; the text scale and the wheel's step stay the defaults.
- **No new `unsafe`.** `zbus` is used through its safe API.
- **Tests run only on a private bus:** a test starts its own `dbus-daemon` with a configuration file of its own, serves a fake Settings portal on it with `zbus`, and connects to that bus's address. A test never talks to the machine's own bus.

## Consequences

- On GNOME and KDE, a program follows the dark style, the accent colour, high contrast and reduced motion the person chose.
- Notifications, logind's events, the portal's `Inhibit` and the Secret Service can be built on the same crate; each still gets its own spec section.
- Linux builds take longer, and the lock file gains 38 crates (counted 2026-12-09). 33 are built on Linux; the other five (`uds_windows`, `memoffset`, `tempfile`, and `windows-sys` and `windows-link` 0.101) are listed for Windows only and never built, as `zbus` is a dependency on Linux only.

## Alternatives considered

Options 2–4 above.
