// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The system's dialogs for `std.app` (spec 14.30, decision 0118),
//! through `rfd`: open, save, folder, message and confirm. Each waits for
//! the person. On a machine with no screen, `rfd` gives what cancelling
//! gives: no path, and no for a question.
//!
//! These need a person at the screen, so the tests can't show them; they
//! check what each gives back is passed on as `std.app` reads it.

use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

/// Which dialog `std.app` asks for, by number.
pub const OPEN: i64 = 0;
pub const SAVE: i64 = 1;
pub const FOLDER: i64 = 2;
pub const MESSAGE: i64 = 3;
pub const CONFIRM: i64 = 4;

/// Shows dialog `which` with `title` and `text`: the words for `MESSAGE`
/// and `CONFIRM`; for `OPEN` and `SAVE`, the file name to start from, then
/// a line for each filter (see `filters`). Gives the path chosen, `"yes"`
/// for a confirmed question, or `""` for none.
pub fn show(which: i64, title: &str, text: &str) -> String {
    let path = |p: Option<std::path::PathBuf>| {
        p.map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let (name, kinds) = filters(text);
    let mut files = FileDialog::new().set_title(title);
    for (kind, extensions) in kinds {
        files = files.add_filter(kind, &extensions);
    }
    match which {
        OPEN => path(files.pick_file()),
        SAVE => path(files.set_file_name(name).save_file()),
        FOLDER => path(FileDialog::new().set_title(title).pick_folder()),
        MESSAGE => {
            MessageDialog::new()
                .set_level(MessageLevel::Info)
                .set_title(title)
                .set_description(text)
                .set_buttons(MessageButtons::Ok)
                .show();
            String::new()
        }
        _ => {
            let answer = MessageDialog::new()
                .set_level(MessageLevel::Info)
                .set_title(title)
                .set_description(text)
                .set_buttons(MessageButtons::YesNo)
                .show();
            yes(&answer).to_string()
        }
    }
}

/// A filter: its name and its extensions.
type Filter<'a> = (&'a str, Vec<&'a str>);

/// A file dialog's text read back: the file name on the first line, and
/// each line after it a filter's name and extensions, split by tabs. A
/// leading dot on an extension is dropped.
fn filters(text: &str) -> (&str, Vec<Filter<'_>>) {
    let mut lines = text.split('\n');
    let name = lines.next().unwrap_or_default();
    let kinds = lines
        .map(|line| {
            let mut parts = line.split('\t');
            let kind = parts.next().unwrap_or_default();
            let extensions = parts
                .map(|e| e.trim_start_matches('.'))
                .filter(|e| !e.is_empty())
                .collect();
            (kind, extensions)
        })
        .collect();
    (name, kinds)
}

/// `"yes"` for a Yes, `""` for anything else.
fn yes(answer: &MessageDialogResult) -> &'static str {
    match answer {
        MessageDialogResult::Yes => "yes",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::{Filter, filters, yes};
    use rfd::MessageDialogResult;

    /// The text `std.app` writes is read back as it was asked: the file
    /// name, then each filter in order.
    #[test]
    fn reads_the_name_and_filters() {
        let cases: [(&str, (&str, Vec<Filter>)); 4] = [
            ("", ("", vec![])),
            ("a.txt", ("a.txt", vec![])),
            (
                "\nImages\tpng\t.jpg\nText\ttxt",
                (
                    "",
                    vec![("Images", vec!["png", "jpg"]), ("Text", vec!["txt"])],
                ),
            ),
            ("b.png\nAny\t", ("b.png", vec![("Any", vec![])])),
        ];
        for (text, want) in cases {
            assert_eq!(filters(text), want, "{text:?}");
        }
    }

    /// Only Yes is a yes: a closed dialog, No and Cancel are no.
    #[test]
    fn only_yes_confirms() {
        assert_eq!(yes(&MessageDialogResult::Yes), "yes");
        for other in [
            MessageDialogResult::No,
            MessageDialogResult::Cancel,
            MessageDialogResult::Ok,
        ] {
            assert_eq!(yes(&other), "");
        }
    }
}
