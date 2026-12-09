// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The accessibility tree: records checked and kept, and turned into
//! AccessKit's `TreeUpdate` (spec 14.22.8).

use super::*;

/// A node as `std.window` gives it: id, role (as `AccessRole` numbers
/// it), state bits, children, name; at 10, 20, 30 × 40.
struct N(u64, u8, u32, &'static [u64], &'static str);

/// The numbers and texts of `nodes`, the whole tree when `whole`.
fn given(whole: bool, nodes: &[N]) -> (Vec<f64>, Vec<String>) {
    let mut numbers = vec![if whole { 1.0 } else { 0.0 }];
    let mut texts = Vec::new();
    for N(id, role, states, children, name) in nodes {
        let head = [*id as f64, f64::from(*role), f64::from(*states)];
        numbers.extend(head);
        numbers.extend([10.0, 20.0, 30.0, 40.0, children.len() as f64]);
        numbers.extend(children.iter().map(|c| *c as f64));
        texts.extend([name.to_string(), format!("value of {id}")]);
    }
    (numbers, texts)
}

fn apply(tree: &mut AccessTree, whole: bool, nodes: &[N]) -> Result<Vec<u64>, String> {
    let (numbers, texts) = given(whole, nodes);
    tree.apply(&numbers, &texts)
}

/// A window (0) holding a button (3) and a list (13) of one item (14).
fn notes() -> AccessTree {
    let mut tree = AccessTree::default();
    let nodes = [
        N(1, 0, 0, &[2, 4], "Notes"),
        N(2, 3, FOCUSED, &[], "Save"),
        N(4, 13, 0, &[5], "Files"),
        N(5, 14, SELECTED, &[], "a.txt"),
    ];
    assert_eq!(apply(&mut tree, true, &nodes), Ok(vec![1, 2, 4, 5]));
    tree
}

fn node(update: &TreeUpdate, id: u64) -> &Node {
    let found = update.nodes.iter().find(|(n, _)| *n == NodeId(id));
    &found.expect("the node is in the update").1
}

#[test]
fn a_whole_tree_becomes_a_full_update() {
    let update = notes().tree_update(None).unwrap();
    assert_eq!(update.tree, Some(TreeInfo::new(NodeId(1))));
    assert_eq!(update.tree_id, TreeId::ROOT);
    assert_eq!(update.focus, NodeId(2));
    let ids: Vec<NodeId> = update.nodes.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, [1, 2, 4, 5].map(NodeId));
    let root = node(&update, 1);
    assert_eq!(root.role(), Role::Window);
    assert_eq!(root.label(), Some("Notes"));
    assert_eq!(root.children(), [NodeId(2), NodeId(4)]);
    let save = node(&update, 2);
    assert_eq!(save.role(), Role::Button);
    assert_eq!(save.value(), Some("value of 2"));
    assert_eq!(save.bounds(), Some(Rect::new(10.0, 20.0, 40.0, 60.0)));
    assert!(save.supports_action(Action::Click) && save.supports_action(Action::Focus));
    assert_eq!(node(&update, 5).is_selected(), Some(true));
}

#[test]
fn roles_and_states_give_accesskit_properties_and_actions() {
    let mut tree = AccessTree::default();
    let nodes = [
        N(1, 0, 0, &[2, 3, 4, 5, 6, 7], "Settings"),
        N(2, 4, 0, &[], "Wrap lines"),
        N(3, 4, MIXED, &[], "All files"),
        N(4, 16, 0, &[], "Volume"),
        N(5, 15, COLLAPSED, &[], "Theme"),
        N(6, 3, DISABLED, &[], "Apply"),
        N(7, 8, READ_ONLY | REQUIRED, &[], "Path"),
    ];
    apply(&mut tree, true, &nodes).unwrap();
    let update = tree.tree_update(None).unwrap();
    assert_eq!(update.focus, NodeId(1), "with none focused, the root is");
    assert_eq!(node(&update, 2).toggled(), Some(Toggled::False));
    assert_eq!(node(&update, 3).toggled(), Some(Toggled::Mixed));
    let volume = node(&update, 4);
    assert!(volume.supports_action(Action::Increment) && !volume.supports_action(Action::Click));
    let theme = node(&update, 5);
    assert_eq!(theme.is_expanded(), Some(false));
    assert!(theme.supports_action(Action::Expand) && !theme.supports_action(Action::Collapse));
    let apply_button = node(&update, 6);
    assert!(apply_button.is_disabled() && !apply_button.supports_action(Action::Click));
    let path = node(&update, 7);
    assert_eq!(path.role(), Role::TextInput);
    assert!(path.is_read_only() && path.is_required());
    assert!(path.supports_action(Action::Focus) && !path.supports_action(Action::Click));
    assert_eq!(node(&update, 1).toggled(), None);
}

#[test]
fn an_update_gives_only_the_changed_nodes_and_moves_the_keyboard() {
    let mut tree = notes();
    let changed = apply(
        &mut tree,
        false,
        &[N(5, 14, SELECTED | FOCUSED, &[], "b.txt")],
    );
    assert_eq!(changed, Ok(vec![5]));
    let update = tree.tree_update(Some(&[5])).unwrap();
    assert_eq!(update.tree, None);
    assert_eq!(update.focus, NodeId(5));
    assert_eq!(update.nodes.len(), 1);
    assert_eq!(node(&update, 5).label(), Some("b.txt"));
    // The button gave up the keyboard.
    assert_eq!(tree.numbers()[HEAD + 2 + 2], 0.0);
}

#[test]
fn a_node_taken_from_its_parent_goes_with_what_is_inside_it() {
    let mut tree = notes();
    let changed = apply(&mut tree, false, &[N(1, 0, 0, &[2], "Notes")]);
    assert_eq!(changed, Ok(vec![1]));
    assert_eq!(tree.texts(), ["Notes", "value of 1", "Save", "value of 2"]);
    // A node given but not reached is left out of the update, as
    // AccessKit asks.
    let changed = apply(&mut tree, false, &[N(9, 10, 0, &[], "alone")]);
    assert_eq!(changed, Ok(vec![]));
    assert_eq!(tree.texts().len(), 4);
}

#[test]
fn a_broken_tree_is_refused_and_the_old_one_kept() {
    let mut tree = notes();
    let before = tree.numbers();
    let broken: [&[N]; 5] = [
        &[N(1, 0, 0, &[2, 2], "twice")],
        &[N(1, 0, 0, &[7], "missing")],
        &[N(1, 0, 0, &[2], "root"), N(2, 1, 0, &[1], "loop")],
        &[N(2, 3, FOCUSED, &[], "a"), N(5, 14, FOCUSED, &[], "b")],
        &[N(5, 14, 0, &[], "a"), N(5, 14, 0, &[], "b")],
    ];
    let why: Vec<String> = (broken.iter())
        .map(|nodes| apply(&mut tree, false, nodes).unwrap_err())
        .collect();
    assert_eq!(
        why,
        [
            "node 2 is a child of more than one node",
            "node 1 has the child 7, which isn't in the tree",
            "the root 1 is a child of node 2",
            "nodes 2 and 5 are both `Focused`",
            "node 5 is given twice",
        ]
    );
    assert_eq!(tree.numbers(), before);
    let mut fresh = AccessTree::default();
    let early = apply(&mut fresh, false, &[N(1, 0, 0, &[], "x")]);
    assert_eq!(
        early.unwrap_err(),
        "`update_accessibility` came before `set_accessibility`"
    );
    assert!(apply(&mut fresh, true, &[]).is_err());
    assert_eq!(fresh.tree_update(None), None);
}

#[test]
fn the_tree_reads_back_as_it_was_given() {
    let tree = notes();
    let (numbers, texts) = given(
        true,
        &[
            N(1, 0, 0, &[2, 4], "Notes"),
            N(2, 3, FOCUSED, &[], "Save"),
            N(4, 13, 0, &[5], "Files"),
            N(5, 14, SELECTED, &[], "a.txt"),
        ],
    );
    assert_eq!(tree.numbers(), numbers[1..]);
    assert_eq!(tree.texts(), texts);
    // A new whole tree takes the old one's place.
    let mut tree = tree;
    apply(&mut tree, true, &[N(8, 0, 0, &[], "Other")]).unwrap();
    assert_eq!(tree.texts(), ["Other", "value of 8"]);
}

#[test]
fn ids_that_no_node_can_have_are_refused() {
    let mut tree = AccessTree::default();
    for bad in [-1.0, 0.5, 9_007_199_254_740_992.0, f64::NAN] {
        let numbers = [1.0, bad, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        assert!(tree.apply(&numbers, &[]).is_err(), "{bad}");
    }
    // A child's id too large to be a node's names none of the tree.
    let numbers = [1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1e300];
    assert!(tree.apply(&numbers, &[]).is_err());
    // Cut numbers.
    assert!(tree.apply(&[1.0, 1.0, 0.0], &[]).is_err());
    assert!(
        tree.apply(&[1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.0, 2.0], &[])
            .is_err()
    );
}

#[test]
fn actions_are_named_as_access_action_gives_them() {
    let named = [
        (Action::Click, "Click"),
        (Action::Focus, "Focus"),
        (Action::Increment, "Increment"),
        (Action::Decrement, "Decrement"),
        (Action::Expand, "Expand"),
        (Action::Collapse, "Collapse"),
    ];
    for (action, name) in named {
        assert_eq!(action_name(action), Some(name));
    }
    assert_eq!(action_name(Action::ScrollDown), None);
    assert_eq!(action_name(Action::SetValue), None);
}
