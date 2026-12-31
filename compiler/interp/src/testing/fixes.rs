// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Crash fix suggestions (spec 11.10). A panic in a generated case is a
//! bug; these are the ways to fix it, each with when to choose it. They
//! are only shown: the developer picks one, because only they know what
//! the input means.

/// "Return an error", for a function whose result type is `ret`.
pub(super) fn error(ret: &str) -> String {
    format!(
        "Return an error. Change the signature to `-> {ret} ! SomeError` and `fail` when the value is bad.\n       Choose this if the value can come from users, files, the network or AI."
    )
}

/// "Forbid it", with a `require`.
pub(super) fn require(condition: &str) -> String {
    format!(
        "Forbid it. Add: require {condition}\n       Choose this if such a value here is always a bug in the calling code."
    )
}

/// "Forbid it", for a condition that names more than the parameters.
pub(super) fn require_that(condition: &str) -> String {
    format!(
        "Forbid it. Add a `require` on the parameters after which this holds: {condition}\n       Choose this if such a value here is always a bug in the calling code."
    )
}

/// Suggested fixes for a panic with `message`, raised at code `at`, in a
/// function whose result type is `ret`.
pub(crate) fn suggest(message: &str, at: &str, ret: &str) -> Vec<String> {
    let error = error(ret);
    if message.starts_with("division by zero") {
        let divisor = at.rsplit(['/', '%']).next().unwrap_or("divisor").trim();
        return vec![
            error,
            require(&format!("{divisor} != 0")),
            format!(
                "Use a default. Add: if {divisor} == 0 {{ return … }}\n       Choose this if a default is a correct answer."
            ),
        ];
    }
    if message.starts_with("index") {
        return vec![
            "Use `list.get(i)`, which returns an optional, with `??` or `if let`.\n       Choose this if a missing item has a sensible default.".into(),
            require("i < list.len()"),
            error,
        ];
    }
    if message.contains("`.unwrap()` on `none`") {
        return vec![
            "Handle `none` with `if let`, `match` or `?? default` instead of `.unwrap()`.".into(),
            error,
        ];
    }
    if message.starts_with("integer overflow") || message == "decimal overflow" {
        return overflow(
            message,
            require("…  (a condition that bounds how large the inputs can be)"),
        );
    }
    if message.starts_with("contract failed: require") {
        let condition = message.trim_start_matches("contract failed: require ");
        return vec![
            format!("Copy that contract onto this function: require {condition}"),
            "Check the value before the call, and handle the bad case.".into(),
        ];
    }
    if message.starts_with("contract failed: ensure")
        || message.starts_with("contract failed: invariant")
    {
        return vec![
            "Fix the function body for this input, or make the contract say what is really meant."
                .into(),
            require("…  (a condition that rules this input out)"),
        ];
    }
    if message.starts_with("stack overflow") {
        return vec![
            "Make sure the recursion reaches its base case for this input.".into(),
            "Use a loop instead of recursion.".into(),
        ];
    }
    vec![
        "If this can happen in production, turn the `panic` into an error variant and `fail` with it.".into(),
        require("…  (a condition that rules this input out)"),
    ]
}

/// The fixes for an overflow, from its message (`integer overflow: x * y
/// doesn't fit in Int32`): a wider type only when there is one, and the
/// checked method of the operator that overflowed.
fn overflow(message: &str, require: String) -> Vec<String> {
    let (calc, ty) = message
        .strip_prefix("integer overflow: ")
        .and_then(|m| m.split_once(" doesn't fit in "))
        .unwrap_or(("", ""));
    let op = calc.split_whitespace().nth(1).unwrap_or("");
    let mut out = vec![require];
    let narrow = ["Int8", "Int16", "Int32", "UInt8", "UInt16", "UInt32"];
    if narrow.contains(&ty) {
        out.push(format!("Use a wider type: `Int` instead of `{ty}`."));
    }
    let method = match op {
        "+" => Some("add"),
        "-" => Some("sub"),
        "*" => Some("mul"),
        "/" => Some("div"),
        _ => None,
    };
    out.push(match method {
        Some(name) => {
            format!("Use `a.checked_{name}(b)` instead of `a {op} b`: it gives `none` on overflow.")
        }
        None => "Use `checked_add` (and similar), which give `none` on overflow.".into(),
    });
    out
}

#[cfg(test)]
mod tests {
    use super::suggest;

    /// The advice names the operator that overflowed, and a wider type
    /// only when there is one.
    #[test]
    fn overflow_advice_fits_the_overflow() {
        let int = suggest(
            "integer overflow: -9223372036854775808 * 2 doesn't fit in Int",
            "n * 2",
            "Int",
        );
        assert!(
            int[1].contains("checked_mul") && int[1].contains("`a * b`"),
            "{int:?}"
        );
        assert!(!int.iter().any(|f| f.contains("wider type")), "{int:?}");
        let small = suggest(
            "integer overflow: 2147483647 + 1 doesn't fit in Int32",
            "n + 1",
            "Int32",
        );
        assert!(small[1].contains("`Int` instead of `Int32`"), "{small:?}");
        assert!(small[2].contains("checked_add"), "{small:?}");
        let other = suggest("decimal overflow", "a * b", "Decimal");
        assert!(
            other.last().unwrap().contains("checked_add` (and similar)"),
            "{other:?}"
        );
    }
}
