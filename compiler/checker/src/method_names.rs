// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The name of every built-in method (spec 14.2), so tools such as code
//! completion can list what a value has: [`crate::builtin_methods`] keeps
//! the names the checker accepts for a type. A test below checks this
//! list against the methods `builtins.rs` and `stdlib.rs` type.

pub(crate) const NAMES: &[&str] = &[
    "abs",
    "accept",
    "accept_tls",
    "add",
    "address",
    "all",
    "any",
    "as_list",
    "bit_and",
    "bit_not",
    "bit_or",
    "bits",
    "bytes",
    "cancel",
    "capitalize",
    "captures",
    "chars",
    "checked_add",
    "checked_div",
    "checked_mul",
    "checked_pow",
    "checked_sub",
    "clamp",
    "clear",
    "client_cert",
    "close",
    "compare",
    "contains",
    "contains_key",
    "count",
    "count_ones",
    "div",
    "div_floor",
    "ends_with",
    "enumerate",
    "filter",
    "find",
    "find_all",
    "find_index",
    "find_last_index",
    "first",
    "flat_map",
    "for_each",
    "fract",
    "get",
    "index_of",
    "insert",
    "is_alphanumeric",
    "is_blank",
    "is_digit",
    "is_empty",
    "is_even",
    "is_finite",
    "is_full",
    "is_infinite",
    "is_letter",
    "is_lower",
    "is_match",
    "is_nan",
    "is_none",
    "is_odd",
    "is_some",
    "is_upper",
    "is_whitespace",
    "join",
    "join_multicast",
    "keys",
    "last",
    "last_index_of",
    "leading_zeros",
    "leave_multicast",
    "len",
    "lines",
    "lower",
    "map",
    "max",
    "max_by",
    "min",
    "min_by",
    "mod",
    "mul",
    "name",
    "named_captures",
    "near",
    "neg",
    "open_stream",
    "pad_left",
    "pad_right",
    "parallel_map",
    "peer",
    "peer_certificate",
    "pop",
    "pow",
    "protocol",
    "push",
    "push_char",
    "put",
    "read",
    "read_stream",
    "read_volatile",
    "receive",
    "rem",
    "remove",
    "remove_prefix",
    "remove_suffix",
    "repeat",
    "replace",
    "replace_all",
    "round",
    "round_even",
    "send",
    "set_no_delay",
    "shared",
    "sort",
    "sort_by",
    "split",
    "start_tls",
    "starts_with",
    "sub",
    "sum",
    "swap",
    "take",
    "text",
    "title",
    "to_list",
    "to_string",
    "trailing_zeros",
    "trim",
    "trim_end",
    "trim_start",
    "try_put",
    "unwrap",
    "update",
    "update_with",
    "upper",
    "value",
    "values",
    "view",
    "wait",
    "weak",
    "words",
    "wrapping_add",
    "wrapping_mul",
    "wrapping_sub",
    "write",
    "write_stream",
    "write_volatile",
    "xxhash64",
];

#[cfg(test)]
mod tests {
    use super::NAMES;

    /// The names in the match arms of function `name` in `src`.
    fn arms(src: &str, name: &str) -> Vec<String> {
        let start = src.find(&format!("fn {name}(")).expect("the function");
        let body = &src[start..];
        let end = body[1..]
            .find("\n    pub(crate) fn ")
            .map_or(body.len(), |e| e + 1);
        let mut out = Vec::new();
        for line in body[..end].lines() {
            let line = line.trim_start();
            let Some((pattern, _)) = line.split_once("=>") else {
                continue;
            };
            if !line.starts_with('"') {
                continue;
            }
            for word in pattern.split('|') {
                let word = word.trim();
                if let Some(w) = word.strip_prefix('"').and_then(|w| w.split('"').next()) {
                    out.push(w.to_string());
                }
            }
        }
        out
    }

    #[test]
    fn every_built_in_method_is_listed() {
        let found = arms(include_str!("builtin_methods.rs"), "builtin_method")
            .into_iter()
            .chain(arms(include_str!("more_methods.rs"), "more_methods"))
            .chain(arms(include_str!("enums.rs"), "enum_method"))
            .chain(arms(include_str!("text_views.rs"), "view_method"));
        let mut missing: Vec<String> = found.filter(|n| !NAMES.contains(&n.as_str())).collect();
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "add to NAMES: {missing:?}");
        assert!(NAMES.windows(2).all(|w| w[0] < w[1]), "keep NAMES sorted");
    }
}
