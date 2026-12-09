// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A window's accessibility tree (spec 14.22.8, decision 0204): the
//! program's nodes, as `std.window` numbers them, kept and checked, and
//! turned into AccessKit's `TreeUpdate`, which screen readers are given.
//!
//! `std.window` gives each node as eight numbers (its id, its role, its
//! states, its bounds' `x`, `y`, width and height, how many children it
//! has), then its children's ids; and two texts, its name and its value.

use accesskit::{Action, Node, NodeId, Rect, Role, Toggled, TreeId, TreeInfo, TreeUpdate};
use std::collections::{BTreeMap, HashSet};

/// The states, one bit each, in the order of `AccessState`.
const FOCUSED: u32 = 1;
const DISABLED: u32 = 2;
const CHECKED: u32 = 4;
const MIXED: u32 = 8;
const SELECTED: u32 = 16;
const EXPANDED: u32 = 32;
const COLLAPSED: u32 = 64;
const READ_ONLY: u32 = 128;
const REQUIRED: u32 = 256;

/// AccessKit's role for each of `AccessRole`'s, in its order.
const ROLES: [Role; 23] = [
    Role::Window,
    Role::Group,
    Role::Dialog,
    Role::Button,
    Role::CheckBox,
    Role::RadioButton,
    Role::Switch,
    Role::Link,
    Role::TextInput,
    Role::MultilineTextInput,
    Role::Label,
    Role::Heading,
    Role::Image,
    Role::List,
    Role::ListItem,
    Role::ComboBox,
    Role::Slider,
    Role::ProgressIndicator,
    Role::Menu,
    Role::MenuItem,
    Role::TabList,
    Role::Tab,
    Role::Toolbar,
];

/// The numbers of a node before its children's ids.
const HEAD: usize = 8;

/// One node, as the program gave it.
#[derive(Clone, Debug, Default, PartialEq)]
struct Part {
    role: u8,
    states: u32,
    /// `x`, `y`, width and height, in pixels from the window's top left.
    bounds: [f64; 4],
    children: Vec<u64>,
    name: String,
    value: String,
}

/// A window's tree: its root, and its nodes by id, each reached from the
/// root once.
#[derive(Clone, Debug, Default)]
pub struct AccessTree {
    root: Option<u64>,
    parts: BTreeMap<u64, Part>,
}

impl AccessTree {
    /// Takes nodes from `std.window`: the whole tree when `numbers`
    /// starts with 1, the changed nodes when it starts with 0. Gives the
    /// ids of the nodes given that are in the tree now, or why the tree
    /// would be broken, leaving it as it was.
    pub fn apply(&mut self, numbers: &[f64], texts: &[String]) -> Result<Vec<u64>, String> {
        let whole = numbers.first().is_some_and(|f| *f != 0.0);
        let given = decode(numbers.get(1..).unwrap_or_default(), texts)?;
        let mut seen = HashSet::new();
        let mut focused = None;
        for (id, part) in &given {
            if !seen.insert(*id) {
                return Err(format!("node {id} is given twice"));
            }
            if part.states & FOCUSED != 0 {
                if let Some(other) = focused {
                    return Err(format!("nodes {other} and {id} are both `Focused`"));
                }
                focused = Some(*id);
            }
        }
        let mut next = if whole {
            AccessTree::default()
        } else if self.root.is_some() {
            self.clone()
        } else {
            return Err("`update_accessibility` came before `set_accessibility`".into());
        };
        if whole {
            next.root = given.first().map(|(id, _)| *id);
        } else if focused.is_some() {
            next.parts.values_mut().for_each(|p| p.states &= !FOCUSED);
        }
        for (id, part) in &given {
            next.parts.insert(*id, part.clone());
        }
        let reached: HashSet<u64> = next.order()?.into_iter().collect();
        next.parts.retain(|id, _| reached.contains(id));
        *self = next;
        let kept = given.into_iter().map(|(id, _)| id);
        Ok(kept.filter(|id| reached.contains(id)).collect())
    }

    /// The ids from the root, each node before its children, in the
    /// order of their parent's `children`; or why not: a child that
    /// isn't in the tree, or that is reached twice.
    fn order(&self) -> Result<Vec<u64>, String> {
        let Some(root) = self.root else {
            return Err("an accessibility tree needs a root node".into());
        };
        let (mut out, mut seen, mut stack) = (Vec::new(), HashSet::from([root]), vec![root]);
        while let Some(id) = stack.pop() {
            out.push(id);
            for c in self.parts[&id].children.iter().rev() {
                if !self.parts.contains_key(c) {
                    return Err(format!(
                        "node {id} has the child {c}, which isn't in the tree"
                    ));
                }
                if !seen.insert(*c) {
                    return Err(if *c == root {
                        format!("the root {c} is a child of node {id}")
                    } else {
                        format!("node {c} is a child of more than one node")
                    });
                }
                stack.push(*c);
            }
        }
        Ok(out)
    }

    /// The tree as `std.window` reads it back: each node's numbers and
    /// children, root first, each node before its children.
    pub fn numbers(&self) -> Vec<f64> {
        let mut out = Vec::new();
        for id in self.order().unwrap_or_default() {
            let p = &self.parts[&id];
            let [x, y, w, h] = p.bounds;
            let count = p.children.len() as f64;
            out.extend([id as f64, f64::from(p.role), f64::from(p.states)]);
            out.extend([x, y, w, h, count]);
            out.extend(p.children.iter().map(|c| *c as f64));
        }
        out
    }

    /// Each node's name and value, in the order of `numbers`.
    pub fn texts(&self) -> Vec<String> {
        let order = self.order().unwrap_or_default();
        let both = |id: &u64| [self.parts[id].name.clone(), self.parts[id].value.clone()];
        order.iter().flat_map(both).collect()
    }

    /// AccessKit's update: the whole tree, or only the nodes `changed`
    /// (as `apply` gave them), with the node that has the keyboard.
    /// `None` before the tree is given.
    pub fn tree_update(&self, changed: Option<&[u64]>) -> Option<TreeUpdate> {
        let root = self.root?;
        let ids = match changed {
            Some(ids) => ids.to_vec(),
            None => self.order().ok()?,
        };
        let nodes = (ids.iter())
            .filter_map(|id| Some((NodeId(*id), node_of(self.parts.get(id)?))))
            .collect();
        let focus = (self.parts.iter())
            .find(|(_, p)| p.states & FOCUSED != 0)
            .map_or(root, |(id, _)| *id);
        Some(TreeUpdate {
            nodes,
            tree: changed.is_none().then(|| TreeInfo::new(NodeId(root))),
            tree_id: TreeId::ROOT,
            focus: NodeId(focus),
        })
    }
}

/// The nodes in `numbers` and `texts`, each with its id; or why they
/// can't be read.
fn decode(numbers: &[f64], texts: &[String]) -> Result<Vec<(u64, Part)>, String> {
    let id_of = |f: f64| {
        let whole = f.fract() == 0.0 && (0.0..9_007_199_254_740_992.0).contains(&f);
        whole.then_some(f as u64)
    };
    let (mut out, mut at) = (Vec::new(), 0);
    while at < numbers.len() {
        let head = numbers
            .get(at..at + HEAD)
            .ok_or("a node's numbers are cut")?;
        let id = id_of(head[0]).ok_or_else(|| format!("{} isn't a node's id", head[0]))?;
        let count = (head[7].max(0.0) as usize).min(numbers.len());
        let ids = numbers.get(at + HEAD..at + HEAD + count);
        let ids = ids.ok_or_else(|| format!("node {id}'s children are cut"))?;
        // An id no node can have names no node of the tree.
        let children = ids.iter().map(|c| id_of(*c).unwrap_or(u64::MAX)).collect();
        let text = |k: usize| texts.get(2 * out.len() + k).cloned().unwrap_or_default();
        let part = Part {
            role: head[1].clamp(0.0, 255.0) as u8,
            states: head[2].clamp(0.0, f64::from(u32::MAX)) as u32,
            bounds: [head[3], head[4], head[5], head[6]],
            children,
            name: text(0),
            value: text(1),
        };
        out.push((id, part));
        at += HEAD + count;
    }
    Ok(out)
}

/// AccessKit's node for `p`.
fn node_of(p: &Part) -> Node {
    let role = ROLES.get(usize::from(p.role)).copied();
    let role = role.unwrap_or(Role::GenericContainer);
    let has = |bit: u32| p.states & bit != 0;
    let mut node = Node::new(role);
    if !p.name.is_empty() {
        node.set_label(p.name.as_str());
    }
    if !p.value.is_empty() {
        node.set_value(p.value.as_str());
    }
    node.set_children(p.children.iter().map(|c| NodeId(*c)).collect::<Vec<_>>());
    let [x, y, w, h] = p.bounds;
    if w > 0.0 || h > 0.0 {
        node.set_bounds(Rect::new(x, y, x + w, y + h));
    }
    if has(DISABLED) {
        node.set_disabled();
    }
    if has(READ_ONLY) {
        node.set_read_only();
    }
    if has(REQUIRED) {
        node.set_required();
    }
    if has(SELECTED) || matches!(role, Role::ListItem | Role::Tab) {
        node.set_selected(has(SELECTED));
    }
    if has(EXPANDED) || has(COLLAPSED) {
        node.set_expanded(has(EXPANDED));
    }
    let toggles = matches!(role, Role::CheckBox | Role::RadioButton | Role::Switch);
    if has(MIXED) {
        node.set_toggled(Toggled::Mixed);
    } else if has(CHECKED) || toggles {
        node.set_toggled(Toggled::from(has(CHECKED)));
    }
    if !has(DISABLED) {
        actions(role, p.states)
            .into_iter()
            .for_each(|a| node.add_action(a));
    }
    node
}

/// The actions a screen reader is offered on a node with `role` and
/// `states` (spec 14.22.8).
fn actions(role: Role, states: u32) -> Vec<Action> {
    let clicked = matches!(
        role,
        Role::Button
            | Role::CheckBox
            | Role::RadioButton
            | Role::Switch
            | Role::Link
            | Role::ListItem
            | Role::ComboBox
            | Role::MenuItem
            | Role::Tab
    );
    let mut out = Vec::new();
    if clicked {
        out.push(Action::Click);
    }
    if clicked
        || matches!(
            role,
            Role::TextInput | Role::MultilineTextInput | Role::Slider
        )
    {
        out.push(Action::Focus);
    }
    if role == Role::Slider {
        out.extend([Action::Increment, Action::Decrement]);
    }
    if states & COLLAPSED != 0 {
        out.push(Action::Expand);
    }
    if states & EXPANDED != 0 {
        out.push(Action::Collapse);
    }
    out
}

/// The name `Event.AccessAction` gives action `a`; `None` for an action
/// no node is offered.
pub fn action_name(a: Action) -> Option<&'static str> {
    Some(match a {
        Action::Click => "Click",
        Action::Focus => "Focus",
        Action::Increment => "Increment",
        Action::Decrement => "Decrement",
        Action::Expand => "Expand",
        Action::Collapse => "Collapse",
        _ => return None,
    })
}

/// Gives window `n` the nodes in `numbers` and `texts`, as `apply` takes
/// them; or why its tree would be broken. On a closed window, nothing.
pub fn set_access(n: i64, numbers: &[f64], texts: &[String]) -> Result<(), String> {
    let mut all = crate::inbox::hub().lock();
    let Some(inbox) = all.get_mut(&n) else {
        return Ok(());
    };
    let kept = inbox.access.apply(numbers, texts)?;
    #[cfg(windows)]
    crate::access_windows::changed(n, inbox, numbers, kept);
    #[cfg(not(windows))]
    let _ = kept;
    Ok(())
}

/// Window `n`'s tree, as `AccessTree::numbers` gives it; none once it
/// is closed.
pub fn access_numbers(n: i64) -> Vec<f64> {
    let all = crate::inbox::hub().lock();
    all.get(&n).map(|i| i.access.numbers()).unwrap_or_default()
}

/// Window `n`'s names and values, as `AccessTree::texts` gives them.
pub fn access_texts(n: i64) -> Vec<String> {
    let all = crate::inbox::hub().lock();
    all.get(&n).map(|i| i.access.texts()).unwrap_or_default()
}

#[cfg(test)]
#[path = "access_tests.rs"]
mod tests;
