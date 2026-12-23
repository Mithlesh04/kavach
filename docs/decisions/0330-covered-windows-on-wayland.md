# 0330. Covered windows on Wayland

- **Status:** Accepted (a maintainer, 2026-12-24)
- **Date:** 2026-12-24
- **Changes:** spec [14.22.10](../spec/14-standard-library/22-window/10-covered-windows.md) (`Event.Covered`); `runtime/window`; adds a vendored, patched `winit` under `runtime/window/vendor/winit/`

## Context

A window no one can see needs no drawing. Roop, a UI framework built on `std.window`, asked how to tell that a window is hidden on Wayland, so it can stop drawing there (its `docs/design/rendering.md`, sections 7 and 9).

`winit` gives `WindowEvent::Occluded` on X11 and macOS. On Wayland it did too from 0.29.2, from xdg-shell's `suspended` state, until 0.29.11 turned it off ([winit #3441](https://github.com/rust-windowing/winit/pull/3441)). The reason given there: a configure takes effect only when the application commits, and drawing after `Occluded` with vsync blocks, so the event alone was "rather useless". `winit` still reads `suspended`, and keeps it.

Two pull requests bring the event back: [#4709](https://github.com/rust-windowing/winit/pull/4709) for the next `winit`, and [#4710](https://github.com/rust-windowing/winit/pull/4710), its backport to 0.30. They only send `Occluded(true)` and `Occluded(false)` when `suspended` is added or removed; every configure still asks for a redraw, and `winit` never commits for the application. #4709 waits on its reviewer (changes asked, 2026-12): a program that stops drawing at once leaves the suspending configure uncommitted, and a compositor that waits for that commit before it finishes rearranging windows pauses up to its timeout. Its author measured that pause at one timeout, about 50 to 200 ms, on a Jay compositor changed to wait so; none of KWin, mutter, Hyprland, cosmic-comp, Sway or stock Jay waits on a hidden window, and none blocks for good.

## Decision

1. `std.window` gets an event, `Covered(on: Bool)` (spec 14.22.10), from `winit`'s `Occluded` on Wayland, X11 and macOS. Windows has no `Occluded` in `winit`, so there the runtime gives `Covered` when the window is minimized and when it leaves that.
2. On Wayland, `winit` 0.30.13 is patched with #4710's change, through a `[patch.crates-io]` in the workspace's `Cargo.toml`.
3. The patched copy lives in `runtime/window/vendor/winit/`, the crate as crates.io publishes it (checksum `a6755fa5…5978d`, as `Cargo.lock` had), committed unchanged first, then patched in a commit of its own. It is excluded from the workspace, so it keeps its own style and lints. It is vendored code, so it is exempt from the 500-line limit and the licence header (`scripts/check-repo.sh` and `.ps1`).
4. It is dropped, and `[patch]` with it, when a `winit` release that `runtime/window` can use gives `Occluded` on Wayland. If `winit` is upgraded first, the patch is carried to the new version, or dropped if it no longer applies; Wayland then gives no `Covered` until a release does.

### The patch

Besides these lines, #4710 adds a changelog entry (`src/changelog/unreleased.md`) and documents the Wayland case in `Occluded`'s comment (`src/event.rs`).

```diff
diff --git src/platform_impl/linux/wayland/event_loop/mod.rs src/platform_impl/linux/wayland/event_loop/mod.rs
--- src/platform_impl/linux/wayland/event_loop/mod.rs
+++ src/platform_impl/linux/wayland/event_loop/mod.rs
@@ -437,6 +437,16 @@ impl<T: 'static> EventLoop<T> {
                 );
             }
 
+            if let Some(occluded) = compositor_update.occluded {
+                callback(
+                    Event::WindowEvent {
+                        window_id: crate::window::WindowId(window_id),
+                        event: WindowEvent::Occluded(occluded),
+                    },
+                    &self.window_target,
+                );
+            }
+
             if compositor_update.close_window {
                 callback(
                     Event::WindowEvent {
diff --git src/platform_impl/linux/wayland/state.rs src/platform_impl/linux/wayland/state.rs
--- src/platform_impl/linux/wayland/state.rs
+++ src/platform_impl/linux/wayland/state.rs
@@ -283,14 +283,22 @@ impl WindowHandler for WinitState {
         };
 
         // Populate the configure to the window.
-        self.window_compositor_updates[pos].resized |= self
-            .windows
-            .get_mut()
-            .get_mut(&window_id)
-            .expect("got configure for dead window.")
-            .lock()
-            .unwrap()
-            .configure(configure, &self.shm, &self.subcompositor_state);
+        let (resized, was_suspended, suspended) = {
+            let mut window = self
+                .windows
+                .get_mut()
+                .get_mut(&window_id)
+                .expect("got configure for dead window.")
+                .lock()
+                .unwrap();
+            let was_suspended = window.is_suspended();
+            let resized = window.configure(configure, &self.shm, &self.subcompositor_state);
+            (resized, was_suspended, window.is_suspended())
+        };
+        self.window_compositor_updates[pos].resized |= resized;
+        if suspended != was_suspended {
+            self.window_compositor_updates[pos].occluded = Some(suspended);
+        }
 
         // NOTE: configure demands wl_surface::commit, however winit doesn't commit on behalf of the
         // users, since it can break a lot of things, thus it'll ask users to redraw instead.
@@ -418,11 +426,20 @@ pub struct WindowCompositorUpdate {
 
     /// Close the window.
     pub close_window: bool,
+
+    /// The window became suspended (`Some(true)`) or stopped being suspended (`Some(false)`).
+    pub occluded: Option<bool>,
 }
 
 impl WindowCompositorUpdate {
     fn new(window_id: WindowId) -> Self {
-        Self { window_id, resized: false, scale_changed: false, close_window: false }
+        Self {
+            window_id,
+            resized: false,
+            scale_changed: false,
+            close_window: false,
+            occluded: None,
+        }
     }
 }
 
diff --git src/platform_impl/linux/wayland/window/state.rs src/platform_impl/linux/wayland/window/state.rs
--- src/platform_impl/linux/wayland/window/state.rs
+++ src/platform_impl/linux/wayland/window/state.rs
@@ -261,6 +261,13 @@ impl WindowState {
         }
     }
 
+    /// Whether the compositor has suspended the window, as of the last configure.
+    pub fn is_suspended(&self) -> bool {
+        self.last_configure
+            .as_ref()
+            .is_some_and(|configure| configure.state.contains(XdgWindowState::SUSPENDED))
+    }
+
     pub fn configure(
         &mut self,
         configure: WindowConfigure,
```

## Consequences

- Roop, and any program, can stop drawing a window the system doesn't show, on every desktop system.
- On Wayland, a program that stops drawing at once may make a compositor that waits for the suspending commit pause up to its timeout. No common compositor waits so today. The runtime doesn't commit for the program, as `winit` doesn't.
- About 3 MB of `winit`'s source is in the repository until the patch is dropped. `cargo update` doesn't move `winit` past the vendored version.
- Compositors without xdg-shell version 6, and those that never send `suspended` (Sway), give no `Covered`; a program draws there as before.

## Alternatives considered

- **No patch; wait for `winit`:** nothing to carry, but no `Covered` on Wayland until #4709 lands, and then only in `winit` 0.31, a larger move.
- **A fork on GitHub, named by `git` in `[patch]`:** no source in the repository, but a repository to publish and keep, and builds that need the network.
- **Reading `suspended` ourselves:** `winit` doesn't expose the xdg toplevel; the runtime would need its own Wayland connection to the same surface, which it can't share.
- **Committing for the program after `Covered(true)`** (#4709's first shape, `notify_presentation_paused`): removes the pause, but a new method for programs, and `winit`'s reviewer refused it.
