// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A window's accessibility tree given to UI Automation (spec 14.22.8,
//! decision 0204), through `accesskit_winit`, so Narrator and other
//! screen readers read it and act in it.
//!
//! Each window has an adapter, made on the event loop's thread before
//! the window is first shown, as AccessKit asks. A screen reader's first
//! question is answered with the tree the window keeps now. A change the
//! program makes is noted in the window's inbox, and the event loop
//! gives AccessKit what changed since it last looked, all read under one
//! lock: so the nodes and the one with the keyboard always agree.

use crate::events::{ACCESS_ACTION, Event};
use crate::inbox::{Inbox, hub};
use accesskit::{ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, TreeUpdate};
use accesskit_winit::Adapter;
use winit::event_loop::ActiveEventLoop;
use winit::window::Window;

/// The changes to a window's tree that AccessKit isn't given yet.
#[derive(Debug, Default, PartialEq)]
pub(crate) enum Pending {
    #[default]
    Nothing,
    /// A whole new tree, with any changes after it.
    Whole,
    /// These nodes, given again or new.
    Nodes(Vec<u64>),
}

impl Pending {
    /// Adds a change: a whole tree for `None`, else the nodes given.
    /// Whether the event loop is to be told: only once, until it looks.
    pub(crate) fn add(&mut self, nodes: Option<Vec<u64>>) -> bool {
        let tell = *self == Pending::Nothing;
        *self = match (std::mem::take(self), nodes) {
            (Pending::Whole, _) | (_, None) => Pending::Whole,
            (Pending::Nodes(mut old), Some(new)) => {
                old.extend(new);
                Pending::Nodes(old)
            }
            (Pending::Nothing, Some(new)) => Pending::Nodes(new),
        };
        tell
    }
}

/// Notes a change to window `n`'s tree: the whole tree when `numbers`
/// starts with 1, else the nodes `kept`; and tells the event loop.
pub(crate) fn changed(n: i64, inbox: &mut Inbox, numbers: &[f64], kept: Vec<u64>) {
    let whole = numbers.first().is_some_and(|f| *f != 0.0);
    if inbox.access_pending.add((!whole).then_some(kept))
        && let Ok(p) = crate::proxy()
    {
        let _ = p.send_event(crate::Command::Access(n));
    }
}

/// Gives window `n`'s adapter, if it has one, what changed in its tree.
pub(crate) fn update(adapter: Option<&mut Adapter>, n: i64) {
    let u = {
        let mut all = hub().lock();
        let Some(inbox) = all.get_mut(&n) else { return };
        match std::mem::take(&mut inbox.access_pending) {
            Pending::Nothing => None,
            Pending::Whole => inbox.access.tree_update(None),
            Pending::Nodes(mut ids) => {
                ids.sort_unstable();
                ids.dedup();
                inbox.access.tree_update(Some(&ids))
            }
        }
    };
    if let (Some(a), Some(u)) = (adapter, u) {
        a.update_if_active(|| u);
    }
}

/// The adapter of window `n`, made before it is first shown.
pub(crate) fn adapter(el: &ActiveEventLoop, window: &Window, n: i64) -> Adapter {
    Adapter::with_direct_handlers(el, window, Handler(n), Handler(n), Handler(n))
}

/// Answers AccessKit for window `n`.
struct Handler(i64);

impl ActivationHandler for Handler {
    /// The tree the window keeps now, so nothing older is given after
    /// it; `None` before the program gives one, and AccessKit shows the
    /// window empty until it does.
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        let mut all = hub().lock();
        let inbox = all.get_mut(&self.0)?;
        let u = inbox.access.tree_update(None)?;
        inbox.access_pending = Pending::Nothing;
        Some(u)
    }
}

impl ActionHandler for Handler {
    /// A screen reader's action, as `Event.AccessAction`: it comes
    /// without `listen_input()` (spec 14.22.8).
    fn do_action(&mut self, request: ActionRequest) {
        let Some(action) = crate::access::action_name(request.action) else {
            return;
        };
        let e = Event {
            kind: ACCESS_ACTION,
            a: request.target_node.0 as f64,
            text: action.into(),
            ..Event::default()
        };
        hub().change(self.0, |inbox| {
            inbox.push(e);
            true
        });
    }
}

impl DeactivationHandler for Handler {
    fn deactivate_accessibility(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::Pending;

    /// Changes add up until the event loop looks; a whole tree takes in
    /// every change before and after it; only the first change tells.
    #[test]
    fn changes_add_up_until_taken() {
        let mut p = Pending::default();
        assert!(p.add(Some(vec![4])));
        assert!(!p.add(Some(vec![2, 4])));
        assert_eq!(p, Pending::Nodes(vec![4, 2, 4]));
        assert!(!p.add(None));
        assert!(!p.add(Some(vec![7])));
        assert_eq!(p, Pending::Whole);
        assert_eq!(std::mem::take(&mut p), Pending::Whole);
        assert!(p.add(None));
    }
}
