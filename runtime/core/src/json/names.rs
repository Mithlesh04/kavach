// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The names fields have in JSON (spec 2.12, *JSON names*, decision
//! 0290): the camelCase rule, and what decoding says about a name that
//! doesn't match. The driver names fields by the rule; the interpreter and
//! native code give the same messages. A field may have several names in
//! JSON, and what decoding does with the others is the caller's choice
//! (decision 0306).

use super::{Tree, path_field};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

thread_local! {
    /// Of the problems noted so far, how many are a field's own name in
    /// place of its JSON name (`Given::Mistaken`).
    static MISTAKES: Cell<usize> = const { Cell::new(0) };
    /// Whether such a name was met, noted or not.
    static MET: Cell<bool> = const { Cell::new(false) };
    /// The fields read by another of their names than the first: the path
    /// with the first, and the path in the data.
    static READ_BY: RefCell<Option<HashMap<String, String>>> = const { RefCell::new(None) };
}

/// How many noted problems are a field's own name in place of its JSON
/// name, to try an inline union's member and take its problems back.
pub fn mistakes() -> usize {
    MISTAKES.get()
}

/// Sets that number.
pub fn set_mistakes(n: usize) {
    MISTAKES.set(n);
}

/// Sets whether such a name was met, giving what it was.
pub fn met_mistake(met: bool) -> bool {
    MET.replace(met)
}

/// Notes that the field whose first name is `first`, of the object at
/// `path`, was read by its name `key`.
pub fn note_read_by(path: &str, first: &str, key: &str) {
    if first != key {
        let (from, to) = (path_field(path, first), path_field(path, key));
        READ_BY.with(|r| {
            r.borrow_mut()
                .get_or_insert_with(HashMap::new)
                .insert(from, to)
        });
    }
}

/// Forgets those notes, before a document is decoded.
pub fn forget_read_by() {
    READ_BY.take();
}

/// Where in the document just decoded the field is whose first name is
/// `first`, of the object at `path`: by the name the data has.
pub fn path_read(path: &str, first: &str) -> String {
    let at = path_field(path, first);
    READ_BY.with(|r| match &*r.borrow() {
        Some(notes) => notes.get(&at).cloned().unwrap_or(at),
        None => at,
    })
}

/// A field's name as `json camel` writes it: each `_` between two of its
/// letters or digits goes, and what follows it is a capital (`user_id` is
/// `userId`, `line_2` is `line2`). A `_` at the start or end stays.
pub fn camel(name: &str) -> String {
    let start = name.len() - name.trim_start_matches('_').len();
    let end = name.trim_end_matches('_').len().max(start);
    let mut out = name[..start].to_string();
    let mut capital = false;
    for c in name[start..end].chars() {
        match c {
            '_' => capital = true,
            c if capital => {
                out.extend(c.to_uppercase());
                capital = false;
            }
            c => out.push(c),
        }
    }
    out.push_str(&name[end..]);
    out
}

/// What decoding does with a field its type doesn't have
/// (`JsonUnknown`, decision 0306), in the order of its variants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Unknown {
    /// A problem at its path.
    Refuse,
    /// Skipped, whatever it is.
    Ignore,
    /// Skipped, but a field's own name where the data has none of its
    /// JSON names is a problem.
    #[default]
    CheckNames,
}

impl Unknown {
    /// `JsonUnknown`'s variant `n`.
    pub fn from_index(n: i64) -> Unknown {
        match n {
            0 => Unknown::Refuse,
            1 => Unknown::Ignore,
            _ => Unknown::CheckNames,
        }
    }
}

/// A field's names: its own, and those it has in JSON, the first for
/// writing. With none, its own is its name in JSON.
pub struct Names<'f, S> {
    pub own: &'f str,
    pub json: &'f [S],
}

impl<'f, S: AsRef<str>> Names<'f, S> {
    /// The name it is written under in JSON.
    pub fn first(&self) -> &'f str {
        self.json.first().map_or(self.own, |j| j.as_ref())
    }

    /// Whether `key` is one of its names in JSON.
    pub fn has(&self, key: &str) -> bool {
        match self.json {
            [] => key == self.own,
            names => names.iter().any(|j| j.as_ref() == key),
        }
    }

    /// The field in the object `given`, of a type with `fields`.
    pub fn given<'t, 'a, T: AsRef<str> + 'a>(
        &self,
        given: &'t [(String, Tree)],
        fields: impl IntoIterator<Item = Names<'a, T>>,
    ) -> Given<'t> {
        let mut found = given.iter().filter(|(k, _)| self.has(k));
        if let Some((key, value)) = found.next() {
            let mut second = None;
            if self.json.len() > 1
                && let Some((twice, _)) = found.next()
            {
                let want = format!("one value for `{}`; the data has `{key}` too", self.own);
                second = Some((twice.as_str(), want));
            }
            return Given::Found(key, value, second);
        }
        let mistaken = !self.json.is_empty()
            && given.iter().any(|(k, _)| k == self.own)
            && !fields.into_iter().any(|f| f.has(self.own));
        match mistaken {
            true => Given::Mistaken,
            false => Given::Missing,
        }
    }

    /// What the field wants when `Given::Mistaken`; `optional`: skipping the
    /// data's name would do, as the field may be missing.
    pub fn mistake(&self, optional: bool) -> String {
        let skip = match optional {
            true => " to read both, or decode with `unknown: JsonUnknown.Ignore` to skip it",
            false => " to read both",
        };
        self.missing([self.own]) + skip
    }

    /// What a missing field wants: ``a field `userId` (`user_id`)``, by its
    /// JSON names, then its own. `given` are the object's keys, when one
    /// that is nearly this field's name should be pointed at.
    pub fn missing<'k>(&self, given: impl IntoIterator<Item = &'k str>) -> String {
        let names = match self.json {
            [] => format!("`{}`", self.own),
            names => quoted(names.iter().map(S::as_ref), " or "),
        };
        let own = match self.has(self.own) {
            true => String::new(),
            false => self.own_after(self.first()),
        };
        let mut out = format!("a field {names}{own}");
        if let Some(key) = given.into_iter().find(|k| self.near(k)) {
            out.push_str(&format!("; the data has `{key}`: {}", self.ways(key)));
        }
        out
    }

    /// `` (`user_id`)``, after what a field named `key` in the data wants:
    /// its own name, when that is another.
    pub fn own_after(&self, key: &str) -> String {
        match key == self.own {
            true => String::new(),
            false => format!(" (`{}`)", self.own),
        }
    }

    /// How to give the field the JSON name `key`: beside the names it has
    /// when those are right, as when `key` is its own name.
    fn ways(&self, key: &str) -> String {
        let camel = match self.json.is_empty() && camel(self.own) == key {
            true => ", or `json camel` before the `{` of its type",
            false => "",
        };
        let keep = self.json.len() > 1 || key == self.own;
        let names = (self.json.iter().filter(|_| keep)).map(S::as_ref);
        let names: Vec<String> = (names.chain([key])).map(|n| format!("\"{n}\"")).collect();
        format!("write `{}: … as {}`{camel}", self.own, names.join(" | "))
    }

    /// Whether `key` is a name of the field but for `_`, `-`, spaces and
    /// capitals.
    fn near(&self, key: &str) -> bool {
        let plain = |s: &str| -> String {
            (s.chars().filter(|c| !matches!(c, '_' | '-' | ' ')))
                .flat_map(char::to_lowercase)
                .collect()
        };
        let key = plain(key);
        key == plain(self.own) || self.json.iter().any(|j| key == plain(j.as_ref()))
    }
}

/// A field in an object of JSON.
#[derive(Debug, PartialEq)]
pub enum Given<'t> {
    /// Its key and value, and the problem when the object has it under a
    /// second name too: at which key, and what was wanted.
    Found(&'t str, &'t Tree, Option<(&'t str, String)>),
    Missing,
    /// Missing, but the object has the field's own name, which no field
    /// of the type has in JSON (decision 0306).
    Mistaken,
}

/// `names`, each in backticks, with `between` between them.
fn quoted<'n>(names: impl Iterator<Item = &'n str>, between: &str) -> String {
    let names: Vec<String> = names.map(|n| format!("`{n}`")).collect();
    names.join(between)
}

/// What is said of `key`, which none of `fields` has in JSON.
pub fn no_field<'f, S: AsRef<str> + 'f>(
    key: &str,
    fields: impl IntoIterator<Item = Names<'f, S>>,
) -> String {
    let mut out = "no field of this name".to_string();
    if let Some(f) = fields.into_iter().find(|f| f.near(key)) {
        out.push_str(&format!("; for `{}`, {}", f.own, f.ways(key)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Given, Names, Tree, camel, no_field};
    use super::{forget_read_by, note_read_by, path_read};

    #[test]
    fn camel_names() {
        for (name, want) in [
            ("id", "id"),
            ("user_id", "userId"),
            ("created_at_ms", "createdAtMs"),
            ("user_url", "userUrl"),
            ("line2", "line2"),
            ("line_2", "line2"),
            ("x_1_y", "x1Y"),
            ("utf8_text", "utf8Text"),
            ("a__b", "aB"),
            ("_id", "_id"),
            ("_user_id", "_userId"),
            ("type_", "type_"),
            ("größe_ö", "größeÖ"),
            ("名前_id", "名前Id"),
            ("_", "_"),
        ] {
            assert_eq!(camel(name), want, "{name}");
        }
    }

    fn names<'f>(own: &'f str, json: &'f [&'f str]) -> Names<'f, &'f str> {
        Names { own, json }
    }

    #[test]
    fn messages_name_the_data_then_the_field() {
        let missing =
            |own, json: &[&str], given: &[&str]| (names(own, json)).missing(given.iter().copied());
        for (own, json, given, want) in [
            ("id", &[][..], &["x"][..], "a field `id`"),
            ("user_id", &["userId"], &[], "a field `userId` (`user_id`)"),
            (
                "user_id",
                &["userId", "uid"],
                &[],
                "a field `userId` or `uid` (`user_id`)",
            ),
            (
                "user_id",
                &["userId", "user_id"],
                &[],
                "a field `userId` or `user_id`",
            ),
            (
                "user_id",
                &[],
                &["x", "userId"],
                "a field `user_id`; the data has `userId`: write `user_id: … as \"userId\"`, or `json camel` before the `{` of its type",
            ),
            (
                "user_id",
                &["userId"],
                &["userID"],
                "a field `userId` (`user_id`); the data has `userID`: write `user_id: … as \"userID\"`",
            ),
            (
                "user_id",
                &["userId"],
                &["user_id"],
                "a field `userId` (`user_id`); the data has `user_id`: write `user_id: … as \"userId\" | \"user_id\"`",
            ),
        ] {
            assert_eq!(missing(own, json, given), want);
        }
        assert_eq!(no_field("x", [names("id", &[])]), "no field of this name");
        assert_eq!(
            no_field("content-type", [names("content_type", &[])]),
            "no field of this name; for `content_type`, write `content_type: … as \"content-type\"`"
        );
    }

    #[test]
    fn a_field_is_found_by_any_of_its_names() {
        let object = |keys: &[&str]| -> Vec<(String, Tree)> {
            keys.iter().map(|k| (k.to_string(), Tree::Null)).collect()
        };
        let id = || names("user_id", &["userId", "uid"]);
        let other = || names("other", &["user_id"]);
        for (keys, key, second) in [
            (&["uid", "x"][..], "uid", None),
            (&["uid", "x", "userId"], "uid", Some("userId")),
            (&["user_id", "userId"], "userId", None),
        ] {
            let given = object(keys);
            let Given::Found(k, _, twice) = id().given(&given, [id()]) else {
                panic!("{keys:?}");
            };
            assert_eq!((k, twice.map(|(k, _)| k)), (key, second));
        }
        // The data's `user_id` is the field's own name, unless another
        // field has it in JSON.
        let own = object(&["user_id"]);
        assert_eq!(id().given(&own, [id()]), Given::Mistaken);
        assert_eq!(id().given(&own, [id(), other()]), Given::Missing);
        assert_eq!(id().given(&object(&["x"]), [id()]), Given::Missing);
        let plain = || names("user_id", &[]);
        assert_eq!(
            plain().given(&object(&["userId"]), [plain()]),
            Given::Missing
        );
    }

    #[test]
    fn a_path_has_the_name_in_the_data() {
        note_read_by("", "userId", "uid");
        assert_eq!(path_read("", "userId"), "uid");
        assert_eq!(path_read("uid", "userId"), "uid.userId");
        forget_read_by();
        assert_eq!(path_read("", "userId"), "userId");
    }
}
