# 0204. Accessibility through AccessKit

- **Status:** Accepted (a maintainer chose AccessKit in `std.window`, 2026-12-08; the API for review)
- **Date:** 2026-12-09
- **Changes:** spec [14.22.8](../spec/14-standard-library/22-window/08-accessibility.md) (`set_accessibility`, `update_accessibility`, `accessibility()`, `Event.AccessAction`)

## Context

A screen reader reads a window to a person who can't see it, and acts in it for them. A window a program draws itself, with `std.gpu` or `present`, is one picture to a screen reader. UI frameworks are packages ([decision 0191](0191-ui-frameworks-as-packages.md)), so the framework knows what is in the window, and `std.window` must let it tell the system (the UI framework's ask 10, to-do step 7 item 2).

Each system has its own interface: UI Automation on Windows (COM), AT-SPI over D-Bus on Linux, the accessibility API of AppKit on macOS. Each is large, and each asks the program questions on the system's own thread at any time.

A maintainer chose AccessKit on 2026-12-08. AccessKit is a Rust library that takes a tree of nodes from the program and answers each system's questions from it. `accesskit_winit` connects it to a `winit` window, as `std.window` has ([decision 0104](0104-windows-through-winit.md)). egui, Bevy, Slint and Xilem use it.

## Decision

- **The program's side is plain records.** `AccessNode` holds an `id`, a `role`, a `name`, a `value`, `states`, the ids of its `children`, and its `bounds`. `win.set_accessibility(tree)` gives the whole tree, the first node its root; `win.update_accessibility(nodes)` gives only the nodes that changed. A screen reader's action comes as `Event.AccessAction(id: Int, action: String)`. This is AccessKit's own shape: a flat list of nodes, children by id, and updates of whole nodes. `AccessRole` and `AccessState` are closed unions of the common parts, mapped onto AccessKit's `Role` and properties.
- **`runtime/window` keeps each window's tree** (`src/access.rs`) and checks it: ids once each, every child in the tree, a child of one parent only, the root of none, at most one node focused. A broken tree is a panic, as AccessKit would stop the program on one; nodes the root no longer reaches are dropped, as AccessKit asks. It turns the records into an `accesskit::TreeUpdate`: whole for `set_accessibility`, the changed nodes for an update.
- **`accesskit` 0.25** is a new dependency of `runtime/window`, with no features. Its one dependency, `uuid`, is already in the build. It is MIT OR Apache-2.0.
- **The systems come through `accesskit_winit` 0.34**, the version for `winit` 0.30, in the next step (to-do T-UI-20, Windows first). It brings `accesskit_windows` 0.35 over `windows` 0.62, already in the build; `accesskit_unix` 0.24 over `zbus` 5 with `async-io`, as [decision 0198](0198-dbus-on-linux.md) already chose; and `accesskit_macos` over `objc2`. Its `unsafe` is inside those crates, so Kavach adds none of its own. `accesskit_winit` is Apache-2.0 only, which a program under Kavach's Apache-2.0 OR MIT may use; a shipped program names it in its notices.
- **Built 2026-12-09 on Windows** (branch ui-20): `accesskit_winit` 0.34 without its default features, a Windows-only dependency, so Linux gets no `accesskit_unix` yet. It brings `accesskit_windows` and `accesskit_consumer` 0.39 (MIT OR Apache-2.0); `accesskit_macos` and `accesskit_ios` are in the lock file only, never built. `accesskit_winit` is Apache-2.0 only.
- Until then, the tree is kept and checked on every system, and no screen reader reads it. Under `kavach test`, the fake window keeps and checks it the same way, and `AccessAction`s come only when a test scripts them.

## Consequences

- A UI package makes its windows readable with three methods and one event; the same tree reaches Windows, Linux and macOS.
- The runtime holds a copy of each tree, as AccessKit asks for the whole tree again when a screen reader starts, at any time.
- The checks run on each call, in time linear in the tree's size.
- What AccessKit offers but `std.window` doesn't yet (tables, numeric values with limits, text selection, the `SetValue` action, custom actions) waits for a need, one field or role at a time.

## Alternatives considered

- **Each system's interface by hand:** COM objects for UI Automation, an AT-SPI server over D-Bus, Objective-C classes for AppKit. Thousands of lines and much `unsafe`, to do what AccessKit does.
- **Nested records** (`children: [AccessNode]`): natural to write, but every change gives the whole tree again, and ids are still needed for actions.
- **A tree of objects the program changes in place** (`win.node(4).set_name("Saved")`): many small calls across to the runtime, and state shared between the program and the runtime's thread. Plain records given in one call keep the runtime's side simple.
- **Actions as a callback:** screen readers ask on the system's thread; an event in the window's stream keeps one place where a program reads what happened.
