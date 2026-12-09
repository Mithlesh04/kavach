// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Regular expressions (spec 14.8), shared by the interpreter and native
//! code so both match the same way.
//!
//! `regex.new` uses the linear-time engine (the `regex` crate): matching
//! time grows with the text only, so no pattern or text can stall a
//! program. `regex.advanced` also allows lookaround and backreferences
//! (the `fancy-regex` crate), with a limit on backtracking.

/// The most backtracking steps an advanced pattern may take in one search
/// (spec 14.8): `find_all`, `replace_all` and `split` start a new count
/// after each match.
const BACKTRACK_LIMIT: usize = 1_000_000;

/// Matching with an advanced pattern did too much work and gave up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GaveUp;

pub type Found<T> = Result<T, GaveUp>;

enum Engine {
    Linear(regex::Regex),
    Advanced(fancy_regex::Regex),
}

pub struct Pattern {
    source: String,
    engine: Engine,
}

impl std::fmt::Debug for Pattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Regex({:?})", self.source)
    }
}

impl PartialEq for Pattern {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
    }
}

fn gave_up<E>(_: E) -> GaveUp {
    GaveUp
}

impl Pattern {
    /// Compiles `source`, or says what is wrong with it.
    pub fn new(source: &str, advanced: bool) -> Result<Pattern, String> {
        let engine = if advanced {
            // `fancy_regex` reads `a{3,1}` as text; the linear engine
            // refuses it, and both engines take the same patterns (14.8).
            if reversed_count(source) {
                return Err(format!(
                    "invalid pattern `{source}`: invalid repetition count range, the start must be <= the end"
                ));
            }
            fancy_regex::RegexBuilder::new(source)
                .backtrack_limit(BACKTRACK_LIMIT)
                .build()
                .map(Engine::Advanced)
                .map_err(|e| format!("invalid pattern `{source}`: {e}"))?
        } else {
            regex::Regex::new(source).map(Engine::Linear).map_err(|e| {
                let text = e.to_string();
                let hint = if text.contains("look-around") || text.contains("backreferences") {
                    "\n  lookaround and backreferences need `regex.advanced`"
                } else {
                    ""
                };
                let why = text
                    .lines()
                    .last()
                    .unwrap_or(&text)
                    .trim()
                    .trim_start_matches("error: ");
                format!("invalid pattern `{source}`: {why}{hint}")
            })?
        };
        Ok(Pattern {
            source: source.to_string(),
            engine,
        })
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn is_match(&self, text: &str) -> Found<bool> {
        match &self.engine {
            Engine::Linear(r) => Ok(r.is_match(text)),
            Engine::Advanced(r) => r.is_match(text).map_err(gave_up),
        }
    }

    pub fn find(&self, text: &str) -> Found<Option<String>> {
        match &self.engine {
            Engine::Linear(r) => Ok(r.find(text).map(|m| m.as_str().to_string())),
            Engine::Advanced(r) => Ok(r
                .find(text)
                .map_err(gave_up)?
                .map(|m| m.as_str().to_string())),
        }
    }

    pub fn find_all(&self, text: &str) -> Found<Vec<String>> {
        match &self.engine {
            Engine::Linear(r) => Ok(r.find_iter(text).map(|m| m.as_str().to_string()).collect()),
            Engine::Advanced(r) => r
                .find_iter(text)
                .map(|m| m.map(|m| m.as_str().to_string()).map_err(gave_up))
                .collect(),
        }
    }

    /// The whole match, then each group (`None` if it didn't take part).
    pub fn captures(&self, text: &str) -> Found<Option<Vec<Option<String>>>> {
        let groups = |n: usize, get: &dyn Fn(usize) -> Option<String>| (0..n).map(get).collect();
        match &self.engine {
            Engine::Linear(r) => Ok(r
                .captures(text)
                .map(|c| groups(c.len(), &|i| c.get(i).map(|m| m.as_str().to_string())))),
            Engine::Advanced(r) => Ok(r
                .captures(text)
                .map_err(gave_up)?
                .map(|c| groups(c.len(), &|i| c.get(i).map(|m| m.as_str().to_string())))),
        }
    }

    /// Each named group that took part in the first match, by name, in
    /// the order the pattern names them.
    pub fn named_captures(&self, text: &str) -> Found<Option<Vec<(String, String)>>> {
        let names: Vec<String> = match &self.engine {
            Engine::Linear(r) => r.capture_names().flatten().map(String::from).collect(),
            Engine::Advanced(r) => r.capture_names().flatten().map(String::from).collect(),
        };
        let found = match &self.engine {
            Engine::Linear(r) => r.captures(text).map(|c| {
                names
                    .iter()
                    .filter_map(|n| c.name(n).map(|m| (n.clone(), m.as_str().to_string())))
                    .collect()
            }),
            Engine::Advanced(r) => r.captures(text).map_err(gave_up)?.map(|c| {
                names
                    .iter()
                    .filter_map(|n| c.name(n).map(|m| (n.clone(), m.as_str().to_string())))
                    .collect()
            }),
        };
        Ok(found)
    }

    /// `text` with the first (or every) match replaced; `$1` and `${name}`
    /// in `with` insert groups.
    pub fn replace(&self, text: &str, with: &str, all: bool) -> Found<String> {
        match (&self.engine, all) {
            (Engine::Linear(r), false) => Ok(r.replace(text, with).into_owned()),
            (Engine::Linear(r), true) => Ok(r.replace_all(text, with).into_owned()),
            (Engine::Advanced(r), _) => r
                .try_replacen(text, if all { 0 } else { 1 }, Expand::new(with))
                .map(|s| s.into_owned())
                .map_err(gave_up),
        }
    }

    pub fn split(&self, text: &str) -> Found<Vec<String>> {
        match &self.engine {
            Engine::Linear(r) => Ok(r.split(text).map(String::from).collect()),
            Engine::Advanced(r) => r
                .split(text)
                .map(|p| p.map(String::from).map_err(gave_up))
                .collect(),
        }
    }
}

/// Fills in `$1` and `${name}` for an advanced pattern, one match at a
/// time in a buffer of its own. `fancy_regex`'s own filling in checks the
/// whole result so far again after each match, so `replace_all` with a
/// group slowed down with the square of the text's length.
struct Expand<'a> {
    with: &'a str,
    piece: String,
    /// The bytes handed to the filling in, all matches together.
    handled: usize,
}

impl<'a> Expand<'a> {
    fn new(with: &'a str) -> Self {
        Expand {
            with,
            piece: String::new(),
            handled: 0,
        }
    }
}

impl fancy_regex::Replacer for Expand<'_> {
    fn replace_append(&mut self, caps: &fancy_regex::Captures<'_, str>, dst: &mut String) {
        self.piece.clear();
        caps.expand(self.with, &mut self.piece);
        self.handled += self.piece.len();
        dst.push_str(&self.piece);
    }

    fn no_expansion(&mut self) -> Option<std::borrow::Cow<'_, str>> {
        fancy_regex::Replacer::no_expansion(&mut self.with)
    }
}

/// Whether `source` repeats something a number of times whose start is
/// more than its end, `a{3,1}`, outside a class and not escaped.
fn reversed_count(source: &str) -> bool {
    let b = source.as_bytes();
    let (mut i, mut class) = (0, false);
    while i < b.len() {
        match b[i] {
            b'\\' => i += 1,
            b'[' => class = true,
            b']' => class = false,
            b'{' if !class => {
                let rest = &source[i + 1..];
                if let Some(end) = rest.find('}')
                    && let Some((lo, hi)) = rest[..end].split_once(',')
                    && let (Ok(lo), Ok(hi)) = (lo.parse::<u64>(), hi.parse::<u64>())
                    && lo > hi
                {
                    return true;
                }
            }
            _ => {}
        }
        i += 1;
    }
    false
}

/// Where the fault is found in a pattern `Pattern::new` refused: its
/// character index, as `BadPattern(at)` gives it (spec 14.8). The linear
/// engine marks it under the pattern with `^`; the advanced one's parser
/// gives its place. 0 when neither says.
pub fn fault_at(source: &str, advanced: bool) -> usize {
    let marked = || match regex::Regex::new(source) {
        Err(regex::Error::Syntax(text)) if !source.contains('\n') => (text.lines())
            .find(|l| l.trim_start().starts_with('^'))
            .and_then(|l| l.find('^'))
            .map(|column| column.saturating_sub(4)),
        _ => None,
    };
    let parsed = || match fancy_regex::Expr::parse_tree(source) {
        Err(fancy_regex::Error::ParseError(at, _)) => {
            Some(source.get(..at).map_or(0, |s| s.chars().count()))
        }
        _ => None,
    };
    let found = if advanced {
        parsed().or_else(marked)
    } else {
        marked().or_else(parsed)
    };
    found.unwrap_or(0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_fault_is_found_where_it_is() {
        assert_eq!(super::fault_at(r"(\d{4}", false), 0);
        assert_eq!(super::fault_at("ab(?=c)", false), 2);
        assert_eq!(super::fault_at("é[", false), 1);
        // The advanced parser finds a group left open at the end.
        assert_eq!(super::fault_at("ab(?<=x", true), 7);
    }

    #[test]
    fn a_count_whose_start_passes_its_end_is_refused_by_both_engines() {
        for advanced in [false, true] {
            assert!(super::Pattern::new("a{3,1}", advanced).is_err());
            assert!(super::Pattern::new("a{1,3}", advanced).is_ok());
            assert!(super::Pattern::new("[{3,1}]", advanced).is_ok());
        }
        assert!(super::Pattern::new(r"a\{3,1}", true).is_ok());
    }

    use super::Pattern;

    #[test]
    fn both_engines_match_the_same_way() {
        for advanced in [false, true] {
            let p = Pattern::new(r"(?<y>\d{4})-(\d{2})", advanced).unwrap();
            assert_eq!(p.is_match("due 2026-10"), Ok(true));
            assert_eq!(
                p.find("a 2026-10 b 2027-01").unwrap().as_deref(),
                Some("2026-10")
            );
            assert_eq!(
                p.find_all("2026-10 2027-01").unwrap(),
                vec!["2026-10", "2027-01"]
            );
            assert_eq!(p.replace("2026-10", "$2/${y}", true).unwrap(), "10/2026");
            assert_eq!(
                p.named_captures("2026-10").unwrap(),
                Some(vec![("y".into(), "2026".into())])
            );
            let comma = Pattern::new(r"\s*,\s*", advanced).unwrap();
            assert_eq!(comma.split("a , b,c").unwrap(), vec!["a", "b", "c"]);
        }
    }

    #[test]
    fn advanced_groups_fill_in_as_fancy_regex_does() {
        let cases = [
            (r"a(?=b)", "abab", "<$0>"),
            (r"(?<w>\w+)(?= )", "one two three", "${w}!$1$$"),
            (r"x*", "axxb", "[$0]"),
            (r"(a)|(b)", "abc", "$2-$1;$9"),
            (r"\b", "hi yo", "|"),
        ];
        for (pattern, text, with) in cases {
            let r = fancy_regex::Regex::new(pattern).unwrap();
            for limit in [0, 1] {
                let ours = r.try_replacen(text, limit, super::Expand::new(with));
                let theirs = r.try_replacen(text, limit, with);
                assert_eq!(ours.unwrap(), theirs.unwrap(), "{pattern} on {text}");
            }
        }
    }

    #[test]
    fn advanced_replace_all_with_a_group_handles_each_match_once() {
        // `fancy_regex`'s own filling in was handed the whole result so
        // far for each match: about n * n / 2 bytes here, not 3 * n.
        use fancy_regex::Replacer;
        let r = fancy_regex::Regex::new(r"a(?=b)").unwrap();
        let text = "ab".repeat(500_000);
        let mut expand = super::Expand::new("<$0>");
        let got = r.try_replacen(&text, 0, expand.by_ref()).unwrap();
        assert_eq!(got.len(), 4 * 500_000);
        assert_eq!(expand.handled, 3 * 500_000);
        let p = Pattern::new(r"a(?=b)", true).unwrap();
        assert_eq!(p.replace(&text, "<$0>", true).unwrap(), got);
    }

    #[test]
    fn lookaround_needs_the_advanced_engine() {
        let err = Pattern::new(r"\d+(?= kg)", false).unwrap_err();
        assert!(err.contains("regex.advanced"), "{err}");
        let p = Pattern::new(r"\d+(?= kg)", true).unwrap();
        assert_eq!(p.find("5 kg").unwrap().as_deref(), Some("5"));
        let twice = Pattern::new(r"(\w+) \1", true).unwrap();
        assert_eq!(twice.is_match("hello hello"), Ok(true));
    }

    #[test]
    fn advanced_patterns_give_up_instead_of_hanging() {
        // The lookahead needs the backtracking engine, and `(?:a|a)*`
        // makes it try every way to split the `a`s.
        let evil = Pattern::new(r"^(?:a|a)*(?!a)c", true).unwrap();
        let text = format!("{}!", "a".repeat(30));
        assert!(evil.is_match(&text).is_err());
        // The linear engine answers at once, whatever the text.
        let safe = Pattern::new(r"^(?:a|a)*c", false).unwrap();
        assert_eq!(safe.is_match(&text), Ok(false));
    }
}
