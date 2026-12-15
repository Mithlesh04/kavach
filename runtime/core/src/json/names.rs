// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The names fields have in JSON (spec 2.12, *JSON names*, decision
//! 0290): the camelCase rule, and what decoding says about a name that
//! doesn't match. The driver names fields by the rule; the interpreter and
//! native code give the same messages.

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

/// What a missing field wants: ``a field `userId` (`user_id`)``, by its
/// JSON name, then its own. `given` are the object's keys, when one that
/// is nearly this field's name should be pointed at.
pub fn missing<'k>(
    name: &str,
    json: Option<&str>,
    given: impl IntoIterator<Item = &'k str>,
) -> String {
    let mut out = format!("a field `{}`{}", json.unwrap_or(name), own(name, json));
    if let Some(key) = given.into_iter().find(|k| near(name, json, k)) {
        out.push_str(&format!(
            "; the data has `{key}`: {}",
            ways(name, json, key)
        ));
    }
    out
}

/// What is said of `key`, which none of `fields` (each its own name, and
/// its JSON name when that is another) has in JSON.
pub fn no_field<'f>(
    key: &str,
    fields: impl IntoIterator<Item = (&'f str, Option<&'f str>)>,
) -> String {
    let mut out = "no field of this name".to_string();
    if let Some((name, json)) = fields.into_iter().find(|(n, j)| near(n, *j, key)) {
        out.push_str(&format!("; for `{name}`, {}", ways(name, json, key)));
    }
    out
}

/// `` (`user_id`)``, after what a field named another way in JSON wants:
/// its own name.
pub fn own(name: &str, json: Option<&str>) -> String {
    json.map_or(String::new(), |_| format!(" (`{name}`)"))
}

/// How to give field `name` the JSON name `key`.
fn ways(name: &str, json: Option<&str>, key: &str) -> String {
    let camel = match json.is_none() && camel(name) == key {
        true => ", or `json camel` before the `{` of its type",
        false => "",
    };
    format!("write `{name}: … as \"{key}\"`{camel}")
}

/// Whether `key` is a name of the field but for `_`, `-`, spaces and
/// capitals.
fn near(name: &str, json: Option<&str>, key: &str) -> bool {
    let plain = |s: &str| -> String {
        (s.chars().filter(|c| !matches!(c, '_' | '-' | ' ')))
            .flat_map(char::to_lowercase)
            .collect()
    };
    let key = plain(key);
    key == plain(name) || json.is_some_and(|j| key == plain(j))
}

#[cfg(test)]
mod tests {
    use super::{camel, missing, no_field};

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

    #[test]
    fn messages_name_the_data_then_the_field() {
        assert_eq!(missing("id", None, ["x"]), "a field `id`");
        assert_eq!(
            missing("user_id", Some("userId"), []),
            "a field `userId` (`user_id`)"
        );
        assert_eq!(
            missing("user_id", None, ["x", "userId"]),
            "a field `user_id`; the data has `userId`: write `user_id: … as \"userId\"`, or `json camel` before the `{` of its type"
        );
        assert_eq!(
            missing("user_id", Some("userId"), ["userID"]),
            "a field `userId` (`user_id`); the data has `userID`: write `user_id: … as \"userID\"`"
        );
        assert_eq!(no_field("x", [("id", None)]), "no field of this name");
        assert_eq!(
            no_field("content-type", [("content_type", None)]),
            "no field of this name; for `content_type`, write `content_type: … as \"content-type\"`"
        );
    }
}
