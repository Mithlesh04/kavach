// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Each key and each text of a `kavach.toml`, with where it is written:
//! for a tool that changes one and keeps the rest of the file as it is
//! (spec 13.13). The file is known to be TOML; this only finds the places.

use std::ops::Range;

/// A key or a text.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Name {
    /// The keys it is under, from the top; a key's own is the last.
    pub path: Vec<String>,
    pub is_key: bool,
    /// Its bytes, quotes included.
    pub at: Range<usize>,
    pub text: String,
}

pub(crate) fn names(text: &str) -> Vec<Name> {
    let mut read = Reader {
        text,
        at: 0,
        out: Vec::new(),
    };
    let mut section = Vec::new();
    loop {
        read.space(true);
        match read.peek() {
            None => return read.out,
            Some('[') => {
                read.skip("[");
                section = read.key(&[]);
                read.skip("]");
            }
            _ => {
                let before = read.at;
                read.pair(&section);
                // Not TOML: nothing after it can be told.
                if read.at == before {
                    return read.out;
                }
            }
        }
    }
}

struct Reader<'t> {
    text: &'t str,
    at: usize,
    out: Vec<Name>,
}

impl Reader<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    /// Past every character of `these` that comes next.
    fn skip(&mut self, these: &str) {
        let rest = self.rest().trim_start_matches(|c| these.contains(c));
        self.at = self.text.len() - rest.len();
    }

    /// Past spaces and, where `lines` may end, line ends and comments.
    fn space(&mut self, lines: bool) {
        loop {
            self.skip(if lines { " \t\r\n" } else { " \t" });
            if !lines || self.peek() != Some('#') {
                return;
            }
            self.at += self.rest().find('\n').unwrap_or(self.rest().len());
        }
    }

    /// A key, `a."b c".d`, under `above`: its whole path.
    fn key(&mut self, above: &[String]) -> Vec<String> {
        let mut path = above.to_vec();
        loop {
            self.space(false);
            let from = self.at;
            let text = match self.peek() {
                Some('"' | '\'') => self.quoted(),
                _ => {
                    let bare = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
                    let rest = self.rest();
                    let end = rest.find(|c| !bare(c)).unwrap_or(rest.len());
                    self.at += end;
                    self.text[from..self.at].to_string()
                }
            };
            if self.at == from {
                return path;
            }
            path.push(text.clone());
            self.out.push(Name {
                path: path.clone(),
                is_key: true,
                at: from..self.at,
                text,
            });
            self.space(false);
            if self.peek() != Some('.') {
                return path;
            }
            self.at += 1;
        }
    }

    fn pair(&mut self, above: &[String]) {
        let path = self.key(above);
        self.skip(" \t=");
        self.value(&path);
    }

    fn value(&mut self, path: &[String]) {
        match self.peek() {
            Some('"' | '\'') => {
                let from = self.at;
                let text = self.quoted();
                self.out.push(Name {
                    path: path.to_vec(),
                    is_key: false,
                    at: from..self.at,
                    text,
                });
            }
            Some(open @ ('[' | '{')) => {
                self.at += 1;
                loop {
                    self.space(true);
                    self.skip(",");
                    self.space(true);
                    let before = self.at;
                    match self.peek() {
                        None => return,
                        Some(']' | '}') => {
                            self.at += 1;
                            return;
                        }
                        _ if open == '[' => self.value(path),
                        _ => self.pair(path),
                    }
                    if self.at == before {
                        return;
                    }
                }
            }
            _ => {
                let end = self.rest().find([',', ']', '}', '#', '\n']);
                self.at += end.unwrap_or(self.rest().len());
            }
        }
    }

    /// A text in quotes, its escapes read.
    fn quoted(&mut self) -> String {
        let rest = self.rest();
        let one = &rest[..1];
        let long = one.repeat(3);
        let quote = if rest.starts_with(&long) { &long } else { one };
        let inner = &rest[quote.len()..];
        let mut end = 0;
        while end < inner.len() && !inner[end..].starts_with(quote) {
            let c = inner[end..].chars().next().map_or(1, char::len_utf8);
            // What an escape has after its `\` ends no text.
            let escaped = one == "\"" && inner[end..].starts_with('\\');
            let next = inner[end + c..].chars().next().map_or(0, char::len_utf8);
            end += if escaped { c + next } else { c };
        }
        let whole = quote.len() * 2 + end.min(inner.len());
        let from = self.at;
        self.at = (from + whole).min(self.text.len());
        let written = &self.text[from..self.at];
        let read = format!("x = {written}").parse::<toml::Table>();
        let value = read.ok().and_then(|t| Some(t["x"].as_str()?.to_string()));
        value.unwrap_or_else(|| inner_of(written))
    }
}

fn inner_of(written: &str) -> String {
    written.trim_matches(['"', '\'']).to_string()
}

#[cfg(test)]
mod tests {
    use super::names;

    #[test]
    fn every_key_and_text_is_found_where_it_is() {
        let text = r#"# [no] "comment"
[package]
name = "shop" # a "comment"
unsafe = true

[architecture]
layers = [
    "ui", # the "top"
    'billing',
]
modules = { "billing" = { may_use = ["libs"] }, libs = { may_use = [] } }

[limits.files]
"src/a b.kav" = 900
log.levels = { orders = "debug" }

[[more]]
path = "C:\\x\"y"
long = """a
"b" """
"#;
        let found: Vec<String> = (names(text).iter())
            .map(|n| {
                let kind = if n.is_key { "key" } else { "text" };
                assert!(text[n.at.clone()].contains(n.text.split(['\\', '"']).next().unwrap()));
                format!("{} {kind} {}", n.path.join("/"), n.text)
            })
            .filter(|n| !n.contains("name") && !n.contains("unsafe"))
            .collect();
        let want = [
            "package key package",
            "architecture key architecture",
            "architecture/layers key layers",
            "architecture/layers text ui",
            "architecture/layers text billing",
            "architecture/modules key modules",
            "architecture/modules/billing key billing",
            "architecture/modules/billing/may_use key may_use",
            "architecture/modules/billing/may_use text libs",
            "architecture/modules/libs key libs",
            "architecture/modules/libs/may_use key may_use",
            "limits key limits",
            "limits/files key files",
            "limits/files/src/a b.kav key src/a b.kav",
            "limits/files/log key log",
            "limits/files/log/levels key levels",
            "limits/files/log/levels/orders key orders",
            "limits/files/log/levels/orders text debug",
            "more key more",
            "more/path key path",
            "more/path text C:\\x\"y",
            "more/long key long",
            "more/long text a\n\"b\" ",
        ];
        assert_eq!(found, want);
    }
}
