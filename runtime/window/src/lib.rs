// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Windows and the input that comes to them (spec 14.22, decision 0104),
//! for the interpreter and native code alike, through `winit`.
//!
//! The system's event loop runs on a thread of its own, started when the
//! first window opens. Windows are known by number. Commands go to the
//! loop through its proxy; events come back into each window's inbox,
//! where `take` finds them.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, OnceLock, mpsc};
use std::time::Duration;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{DeviceEvent, DeviceId, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::window::{CursorGrabMode, Fullscreen, Window, WindowId};

mod access;
#[cfg(windows)]
mod access_windows;
mod calls;
mod drag;
#[cfg(windows)]
mod drag_windows;
mod events;
mod inbox;
#[cfg(any(windows, test))]
mod menu_keys;
mod menus;
#[cfg(windows)]
mod menus_windows;
mod monitors;
mod pixels;
#[cfg(all(unix, not(target_os = "macos")))]
mod pixels_x11;
mod preferences;
mod settings;
pub use access::{AccessTree, access_numbers, access_texts, action_name, set_access};
pub use calls::*;
pub use drag::{DRAG_CANCELLED, DRAG_COPIED, DRAG_MOVED, DRAG_UNAVAILABLE, drag_out};
pub use events::*;
use inbox::{Inbox, hub};
pub use inbox::{
    Waker, deliver_input, frame_shown, listen_input, on_event, ready, scale, size, take,
    take_numbers, texts, transparent, wake,
};
pub use menus::{MenuItem, menu, read_menu};
pub use monitors::Monitor;
pub use pixels::{
    PRESENT_AFTER_SCREEN, PresentError, SCREEN_AFTER_PIXELS, drawn_with_gpu, may_draw_with_gpu,
    present, to_0rgb,
};
pub use preferences::preference_numbers;
pub use settings::Settings;

/// How long the event loop waits for a frame after a `Redraw`, while the
/// system may be in its own loop of a resize (spec 14.22).
const FRAME_WAIT: Duration = Duration::from_millis(50);

/// What a program asks the event loop to do.
enum Command {
    Open(String, Settings, mpsc::Sender<Result<i64, String>>),
    Title(i64, String),
    /// A change `set_id` makes (spec 14.22.3): which, and its numbers.
    Set(i64, i64, Vec<i64>),
    /// The screens connected (spec 14.22.3).
    Monitors(mpsc::Sender<Vec<Monitor>>),
    /// What `info_id` asks of a window: which, and where to answer.
    Ask(i64, i64, mpsc::Sender<Vec<i64>>),
    Fullscreen(i64, bool),
    LockCursor(i64, bool),
    /// Input methods on or off (spec 14.22.2).
    TextInput(i64, bool),
    /// Where the caret is: `x`, `y`, width and height in pixels.
    Caret(i64, [f64; 4]),
    Close(i64),
    /// Runs on the event loop's thread with the window, or `None` once it
    /// is closed: some systems give a window's handle only there.
    Run(i64, Box<dyn FnOnce(Option<Arc<Window>>) + Send>),
    /// A picture of the program's own pixels to show (spec 14.22.5).
    Present(i64, pixels::Shown),
    /// The window's accessibility tree changed (spec 14.22.8).
    #[cfg(windows)]
    Access(i64),
}

/// The running event loop, or why there is none.
fn proxy() -> Result<&'static EventLoopProxy<Command>, String> {
    static LOOP: OnceLock<Result<EventLoopProxy<Command>, String>> = OnceLock::new();
    LOOP.get_or_init(start).as_ref().map_err(Clone::clone)
}

/// Starts the event loop on a thread of its own.
fn start() -> Result<EventLoopProxy<Command>, String> {
    let (tell, told) = mpsc::channel();
    std::thread::Builder::new()
        .name("kavach-window".into())
        .spawn(move || match event_loop() {
            Ok(el) => {
                let _ = tell.send(Ok(el.create_proxy()));
                let _ = el.run_app(&mut App::default());
            }
            Err(why) => {
                let _ = tell.send(Err(why));
            }
        })
        .map_err(|e| e.to_string())?;
    told.recv().map_err(|e| e.to_string())?
}

/// An event loop that may run on any thread: the program's own first
/// thread runs the program.
fn event_loop() -> Result<EventLoop<Command>, String> {
    #[cfg(target_os = "macos")]
    {
        Err("macOS shows windows only from a program's first thread (spec 14.22)".into())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let mut b = EventLoop::<Command>::with_user_event();
        #[cfg(windows)]
        winit::platform::windows::EventLoopBuilderExtWindows::with_any_thread(&mut b, true);
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            winit::platform::x11::EventLoopBuilderExtX11::with_any_thread(&mut b, true);
            winit::platform::wayland::EventLoopBuilderExtWayland::with_any_thread(&mut b, true);
        }
        b.build().map_err(|e| shown_error(&e))
    }
}

/// The event loop's side: the windows, by number and by `winit`'s id.
#[derive(Default)]
struct App {
    windows: HashMap<i64, Arc<Window>>,
    numbers: HashMap<WindowId, i64>,
    next: i64,
    focused: Option<i64>,
    /// Windows whose pointer `lock_cursor` hides, and those whose pointer
    /// `set_cursor(Cursor.Hidden)` hides (spec 14.22.3).
    locked: HashSet<i64>,
    hidden: HashSet<i64>,
    /// The windows that have an owner: its number, and whether they are
    /// modal (spec 14.22.3).
    owned: HashMap<i64, (i64, bool)>,
    /// The surfaces of the windows given pixels (spec 14.22.5).
    pixels: pixels::Surfaces,
    /// What gives each window's tree to UI Automation (spec 14.22.8).
    #[cfg(windows)]
    access: HashMap<i64, accesskit_winit::Adapter>,
}

impl App {
    fn open(&mut self, el: &ActiveEventLoop, title: &str, s: &Settings) -> Result<i64, String> {
        let owner = self.windows.get(&s.owner).cloned();
        let mut attributes = s.attributes(title);
        // An owned window's position counts from its owner's inside.
        if let (Some(o), Some((x, y))) = (&owner, s.position) {
            let (ox, oy) = settings::origin(o);
            let at = (i64::from(x) + ox, i64::from(y) + oy);
            attributes = attributes.with_position(winit::dpi::PhysicalPosition::new(
                i32::try_from(at.0).unwrap_or(0),
                i32::try_from(at.1).unwrap_or(0),
            ));
        }
        let attributes = settings::owned(attributes, owner.as_deref(), s);
        // AccessKit's adapter is made before the window is first shown.
        #[cfg(windows)]
        let attributes = attributes.with_visible(false);
        let window = Arc::new(el.create_window(attributes).map_err(|e| shown_error(&e))?);
        self.next += 1;
        let n = self.next;
        let size = window.inner_size();
        let inbox = Inbox {
            size: (size.width, size.height),
            scale: window.scale_factor(),
            transparent: s.has(settings::TRANSPARENT),
            owner: if owner.is_some() { s.owner } else { 0 },
            ..Inbox::default()
        };
        if let Some(o) = &owner {
            let modal = s.has(settings::MODAL);
            if modal {
                settings::block(o, true);
            }
            self.owned.insert(n, (s.owner, modal));
        }
        hub().add(n, inbox);
        #[cfg(windows)]
        {
            self.access
                .insert(n, access_windows::adapter(el, &window, n));
            window.set_visible(true);
        }
        self.numbers.insert(window.id(), n);
        self.windows.insert(n, window);
        preferences::look(self.windows.keys().copied());
        Ok(n)
    }

    /// Where the positions of window `n` count from: its owner's inside,
    /// or the desktop's corner.
    fn origin_of(&self, n: i64) -> (i64, i64) {
        (self.owned.get(&n))
            .and_then(|(o, _)| self.windows.get(o))
            .map_or((0, 0), |o| settings::origin(o))
    }

    /// What `info_id` asks of window `n`: its position, or its handle.
    fn ask(&self, n: i64, which: i64) -> Vec<i64> {
        let Some(w) = self.windows.get(&n) else {
            return unknown(which);
        };
        match which {
            settings::POSITION => {
                let ((x, y), (ox, oy)) = (settings::position_of(w), self.origin_of(n));
                vec![x - ox, y - oy]
            }
            settings::HANDLE => settings::handle_of(w),
            settings::STATE => vec![settings::look_at_state(n, w)],
            _ => Vec::new(),
        }
    }
}

/// What `info` gives for a closed window: all 0, `Normal` for its state.
fn unknown(which: i64) -> Vec<i64> {
    let count = match which {
        settings::HANDLE => 3,
        settings::STATE => 1,
        _ => 2,
    };
    vec![0; count]
}

impl ApplicationHandler<Command> for App {
    fn resumed(&mut self, _: &ActiveEventLoop) {}

    fn user_event(&mut self, el: &ActiveEventLoop, command: Command) {
        match command {
            Command::Open(title, settings, reply) => {
                let _ = reply.send(self.open(el, &title, &settings));
            }
            Command::Ask(n, which, reply) => {
                let _ = reply.send(self.ask(n, which));
            }
            Command::Monitors(reply) => {
                let _ = reply.send(monitors::read(el));
            }
            Command::Set(n, settings::CURSOR, values) => {
                if let Some(w) = self.windows.get(&n) {
                    let shape = settings::cursor(values.first().copied().unwrap_or(0));
                    if let Some(icon) = shape {
                        w.set_cursor(icon);
                        self.hidden.remove(&n);
                    } else {
                        self.hidden.insert(n);
                    }
                    w.set_cursor_visible(shape.is_some() && !self.locked.contains(&n));
                }
            }
            Command::Set(n, which, mut values) => {
                if which == settings::POSITION && values.len() == 2 {
                    let (ox, oy) = self.origin_of(n);
                    values = vec![values[0] + ox, values[1] + oy];
                }
                if let Some(w) = self.windows.get(&n) {
                    settings::apply(w, which, &values);
                    if (settings::MINIMIZE..=settings::RESTORE).contains(&which) {
                        settings::look_at_state(n, w);
                    }
                }
            }
            Command::Title(n, title) => {
                if let Some(w) = self.windows.get(&n) {
                    w.set_title(&title);
                }
            }
            Command::Fullscreen(n, on) => {
                if let Some(w) = self.windows.get(&n) {
                    w.set_fullscreen(on.then_some(Fullscreen::Borderless(None)));
                    settings::look_at_state(n, w);
                }
            }
            Command::LockCursor(n, on) => {
                if let Some(w) = self.windows.get(&n) {
                    let mode = if on {
                        CursorGrabMode::Locked
                    } else {
                        CursorGrabMode::None
                    };
                    // Some systems confine the pointer but can't lock it.
                    if w.set_cursor_grab(mode).is_err() && on {
                        let _ = w.set_cursor_grab(CursorGrabMode::Confined);
                    }
                    if on {
                        self.locked.insert(n);
                    } else {
                        self.locked.remove(&n);
                    }
                    w.set_cursor_visible(!on && !self.hidden.contains(&n));
                }
            }
            Command::TextInput(n, on) => {
                if let Some(w) = self.windows.get(&n) {
                    w.set_ime_allowed(on);
                }
            }
            Command::Caret(n, [x, y, width, height]) => {
                if let Some(w) = self.windows.get(&n) {
                    w.set_ime_cursor_area(
                        winit::dpi::PhysicalPosition::new(x, y),
                        PhysicalSize::new(width, height),
                    );
                }
            }
            Command::Run(n, f) => f(self.windows.get(&n).cloned()),
            Command::Present(n, shown) => {
                pixels::take(&mut self.pixels, n, self.windows.get(&n), shown);
            }
            #[cfg(windows)]
            Command::Access(n) => access_windows::update(self.access.get_mut(&n), n),
            Command::Close(n) => {
                // The adapter goes before its window.
                #[cfg(windows)]
                self.access.remove(&n);
                if let Some(w) = self.windows.remove(&n) {
                    self.numbers.remove(&w.id());
                }
                self.locked.remove(&n);
                self.hidden.remove(&n);
                self.pixels.remove(&n);
                // A modal window's owner takes input again.
                if let Some((o, true)) = self.owned.remove(&n)
                    && let Some(owner) = self.windows.get(&o)
                {
                    settings::block(owner, false);
                }
                hub().remove(n);
            }
        }
    }

    fn window_event(&mut self, _: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(&n) = self.numbers.get(&id) else {
            return;
        };
        #[cfg(windows)]
        if let (Some(a), Some(w)) = (self.access.get_mut(&n), self.windows.get(&n)) {
            a.process_event(w, &event);
        }
        if let WindowEvent::Focused(on) = event {
            self.focused = on.then_some(n);
        }
        // The desktop's preferences may have changed (spec 14.22.4).
        if matches!(
            event,
            WindowEvent::ThemeChanged(_) | WindowEvent::Focused(true)
        ) {
            preferences::look(self.windows.keys().copied());
        }
        let redraw = matches!(event, WindowEvent::RedrawRequested);
        // No system tells each change of a window's state, so it is
        // looked at when the window may have changed (spec 14.22.6).
        let may_have_changed = matches!(
            event,
            WindowEvent::Resized(_)
                | WindowEvent::Moved(_)
                | WindowEvent::Focused(_)
                | WindowEvent::Occluded(_)
        );
        // A window given pixels shows them again by itself (spec 14.22.5).
        if redraw {
            pixels::again(&mut self.pixels, n, self.windows.get(&n));
        }
        let seen = inbox::shown(n);
        // Where a file dragged in is: `winit` doesn't say (spec 14.22.3).
        let dragged = matches!(
            event,
            WindowEvent::HoveredFile(_) | WindowEvent::DroppedFile(_)
        );
        let place = (self.windows.get(&n))
            .filter(|_| dragged)
            .and_then(|w| drag::drop_place(w));
        hub().change(n, |inbox| {
            if let Some(at) = place {
                inbox.pointer = at;
            }
            let events = events::translate(event, inbox);
            let any = !events.is_empty();
            events.into_iter().for_each(|e| inbox.push(e));
            any
        });
        if let (true, Some(w)) = (may_have_changed, self.windows.get(&n)) {
            settings::look_at_state(n, w);
        }
        // A window the program draws into is drawn again before the
        // system goes on: so while a person drags its border, it is drawn
        // at each new size (spec 14.22).
        if let (true, Some(seen @ 1..)) = (redraw, seen) {
            inbox::wait_for_frame(n, seen, FRAME_WAIT);
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        let (DeviceEvent::MouseMotion { delta }, Some(n)) = (event, self.focused) else {
            return;
        };
        hub().change(n, |inbox| {
            if inbox.input {
                inbox.push(plain(MOTION, delta.0, delta.1));
            }
            inbox.input
        });
    }
}

#[cfg(test)]
mod state_tests;
#[cfg(test)]
mod tests;

mod errors;
use errors::shown_error;
