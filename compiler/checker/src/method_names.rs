// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The name of every built-in method (spec 14.2), so tools such as code
//! completion can list what a value has: [`crate::builtin_methods`] keeps
//! the names the checker accepts for a type. The catalog's names
//! (`kavach_kir::catalog`) and those of the methods typed by hand, which
//! a test below checks against the checker's match arms.

use std::sync::OnceLock;

/// Every built-in method's name, sorted.
pub(crate) fn all() -> &'static [&'static str] {
    static ALL: OnceLock<Vec<&'static str>> = OnceLock::new();
    ALL.get_or_init(|| {
        let catalog = kavach_kir::catalog::BUILTINS.iter().map(|b| b.name);
        let mut all: Vec<&str> = NAMES.iter().copied().chain(catalog).collect();
        all.sort_unstable();
        all.dedup();
        all
    })
}

/// The methods typed by hand (`builtin_methods.rs`, `more_methods.rs`,
/// `enums.rs`, `text_views.rs`).
const NAMES: &[&str] = &[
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
    "call",
    "cancel",
    "captures",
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
    "crc32c",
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
    "is_empty",
    "is_even",
    "is_finite",
    "is_full",
    "is_infinite",
    "is_match",
    "is_nan",
    "is_none",
    "is_odd",
    "is_some",
    "join",
    "join_multicast",
    "keys",
    "last",
    "leading_zeros",
    "leave_multicast",
    "len",
    "lines",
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
    "value",
    "values",
    "view",
    "wait",
    "weak",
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
        // To the next function, `pub(crate)` or not.
        let end = ["\n    pub(crate) fn ", "\n    fn "]
            .iter()
            .filter_map(|f| body[1..].find(f))
            .min()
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
        let found = arms(include_str!("builtin_methods.rs"), "core_method")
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
