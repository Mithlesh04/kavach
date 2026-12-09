// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The system's menus (spec 14.22.9): a menu as `std.window.menus` sends
//! it, six texts an item, read back into items; and the system's menu
//! bar and menu at a place, where they are built.

/// One line of a menu, as `std.window`'s `MenuItem` is.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuItem {
    /// A command, picked by its id.
    Item {
        id: String,
        label: String,
        shortcut: String,
        enabled: bool,
        checked: bool,
    },
    /// A menu of its own.
    Submenu {
        label: String,
        enabled: bool,
        items: Vec<MenuItem>,
    },
    /// A line between groups.
    Separator,
}

/// Gives window `n` a menu bar of the menu in `texts` (`at` is `None`),
/// or opens it with its top-left corner at `at`. On a closed window, or
/// a menu at a place with no items, nothing is shown.
pub fn menu(n: i64, texts: &[String], at: Option<(f64, f64)>) -> Result<(), String> {
    let items = read_menu(texts);
    if !crate::inbox::is_open(n) || at.is_some() && items.is_empty() {
        return Ok(());
    }
    system_menu(n, items, at)
}

/// Windows' menus, called by hand (decision 0207) on the event loop's
/// thread, which owns the window. A menu at a place waits there until it
/// closes, so it is asked for without waiting (spec 14.22.9).
#[cfg(windows)]
fn system_menu(n: i64, items: Vec<MenuItem>, at: Option<(f64, f64)>) -> Result<(), String> {
    match at {
        None => {
            let set = move |w: std::sync::Arc<winit::window::Window>| {
                crate::menus_windows::set_bar(n, &w, &items)
            };
            // A window closed meanwhile shows nothing.
            crate::calls::with_window(n, set).unwrap_or(Ok(()))
        }
        Some(place) => {
            crate::calls::on_window(n, move |w| crate::menus_windows::show(n, &w, &items, place));
            Ok(())
        }
    }
}

/// Linux and macOS have no menus yet (spec 14.22.9).
#[cfg(not(windows))]
fn system_menu(_n: i64, _items: Vec<MenuItem>, _at: Option<(f64, f64)>) -> Result<(), String> {
    Err("this system's menus aren't built yet".to_string())
}

/// Window `n` gets `MenuChosen` for the item `id`: the person picked it.
#[cfg(windows)]
pub(crate) fn menu_chosen(n: i64, id: &str) {
    crate::inbox::hub().change(n, |inbox| {
        inbox.push(crate::events::Event {
            kind: crate::events::MENU_CHOSEN,
            text: id.to_string(),
            ..crate::events::Event::default()
        });
        true
    });
}

/// The items of a menu sent as six texts an item: its depth, its kind,
/// its id, its label, its shortcut and its flags (`1` or `0` for enabled,
/// then checked), each submenu's items right after it, one deeper. Texts
/// left over at the end are dropped.
pub fn read_menu(texts: &[String]) -> Vec<MenuItem> {
    let (rows, _) = texts.as_chunks::<6>();
    let mut at = 0;
    items_at(rows, &mut at, 0)
}

/// The items from row `at` on that are `depth` deep, up to the first
/// that is less deep.
fn items_at(rows: &[[String; 6]], at: &mut usize, depth: usize) -> Vec<MenuItem> {
    let mut out = Vec::new();
    while let Some(row) = rows.get(*at) {
        let deep: usize = row[0].parse().unwrap_or(0);
        if deep < depth {
            break;
        }
        *at += 1;
        let flag = |k: usize| row[5].as_bytes().get(k) == Some(&b'1');
        out.push(match row[1].as_str() {
            "Item" => MenuItem::Item {
                id: row[2].clone(),
                label: row[3].clone(),
                shortcut: row[4].clone(),
                enabled: flag(0),
                checked: flag(1),
            },
            "Submenu" => MenuItem::Submenu {
                label: row[3].clone(),
                enabled: flag(0),
                items: items_at(rows, at, deep + 1),
            },
            _ => MenuItem::Separator,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(all: &[&str]) -> Vec<String> {
        all.iter().map(|t| t.to_string()).collect()
    }

    #[test]
    fn a_menu_is_read_back_with_its_submenus() {
        let sent = texts(&[
            "0",
            "Submenu",
            "",
            "&File",
            "",
            "10", //
            "1",
            "Item",
            "save",
            "&Save",
            "Ctrl+KeyS",
            "00", //
            "1",
            "Separator",
            "",
            "",
            "",
            "10", //
            "1",
            "Submenu",
            "",
            "Recent",
            "",
            "10", //
            "2",
            "Item",
            "r1",
            "a.txt",
            "",
            "11", //
            "0",
            "Item",
            "help",
            "Help",
            "",
            "10",
        ]);
        let item = |id: &str, label: &str, shortcut: &str, enabled, checked| MenuItem::Item {
            id: id.into(),
            label: label.into(),
            shortcut: shortcut.into(),
            enabled,
            checked,
        };
        let recent = MenuItem::Submenu {
            label: "Recent".into(),
            enabled: true,
            items: vec![item("r1", "a.txt", "", true, true)],
        };
        let file = MenuItem::Submenu {
            label: "&File".into(),
            enabled: true,
            items: vec![
                item("save", "&Save", "Ctrl+KeyS", false, false),
                MenuItem::Separator,
                recent,
            ],
        };
        let help = item("help", "Help", "", true, false);
        assert_eq!(read_menu(&sent), vec![file, help]);
    }

    #[test]
    fn nothing_sent_is_no_items() {
        assert_eq!(read_menu(&[]), vec![]);
        assert_eq!(read_menu(&texts(&["0", "Item"])), vec![]);
    }

    #[test]
    fn a_closed_window_or_an_empty_menu_at_a_place_shows_nothing() {
        // No window numbered -7 is open.
        let one = texts(&["0", "Item", "a", "A", "", "10"]);
        assert_eq!(menu(-7, &one, None), Ok(()));
        assert_eq!(menu(-7, &one, Some((1.0, 2.0))), Ok(()));
    }
}
