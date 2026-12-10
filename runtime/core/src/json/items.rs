// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A JSON array read item by item (`json.items<T>`, spec 2.12): its bytes
//! go in as they come, in pieces of any size, and each item's text comes
//! out once it is whole. Only the item being read is kept, so an array of
//! any size needs about as much memory as its largest item. The
//! interpreter and native code both decode each item's text as
//! `json.decode` does, so they give the same items and the same errors.

use super::Error;

/// Why the text is not an array of items.
#[derive(Clone, Debug, PartialEq)]
pub enum Failed {
    /// The text is JSON, but not an array: decoding wanted one.
    NotArray,
    Json(Error),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    /// Before the `[`.
    Before,
    /// After the `[`: an item or `]`.
    First,
    /// After a `,`: an item.
    Next,
    /// Inside an item.
    Item,
    /// After the `]`: only white space.
    After,
    Failed,
}

/// The array read so far.
#[derive(Debug)]
pub struct Items {
    /// The bytes not handed out yet: the item being read, from its start.
    buf: Vec<u8>,
    /// How far `buf` is scanned.
    at: usize,
    state: State,
    /// How deep the item's arrays and objects are, at `at`.
    depth: usize,
    in_text: bool,
    escaped: bool,
    /// No more bytes will come.
    ended: bool,
    max_bytes: usize,
    /// The line and column (counting characters, from 1) of `buf[at]`.
    line: usize,
    column: usize,
}

fn white(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

impl Items {
    /// An array whose items may each be up to `max_bytes` long.
    pub fn new(max_bytes: usize) -> Items {
        Items {
            buf: Vec::new(),
            at: 0,
            state: State::Before,
            depth: 0,
            in_text: false,
            escaped: false,
            ended: false,
            max_bytes,
            line: 1,
            column: 1,
        }
    }

    /// The bytes that came next.
    pub fn feed(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    /// No more bytes will come.
    pub fn end(&mut self) {
        self.ended = true;
    }

    /// Whether the array was read to its end, and the text with it, or
    /// an error ended it.
    pub fn done(&self) -> bool {
        self.state == State::Failed
            || (self.state == State::After && self.ended && self.at == self.buf.len())
    }

    fn syntax(&mut self, message: &str) -> Failed {
        self.state = State::Failed;
        Failed::Json(Error::Syntax {
            line: self.line,
            column: self.column,
            message: message.to_string(),
        })
    }

    /// Moves past `buf[at]`.
    fn step(&mut self) {
        let b = self.buf[self.at];
        if b == b'\n' {
            (self.line, self.column) = (self.line + 1, 1);
        } else if b & 0xC0 != 0x80 {
            self.column += 1;
        }
        self.at += 1;
    }

    /// Lets go of the bytes before `at`, which are white space or handed
    /// out.
    fn drop_read(&mut self) {
        self.buf.drain(..self.at);
        self.at = 0;
    }

    /// The next item's text. `Ok(None)` when more bytes are needed, or
    /// when the array has ended (`done`). After `end`, it never asks for
    /// more: it gives an item, the end or an error.
    pub fn next_item(&mut self) -> Result<Option<String>, Failed> {
        loop {
            if self.state == State::Failed {
                return Ok(None);
            }
            let Some(&b) = self.buf.get(self.at) else {
                return self.at_end();
            };
            match self.state {
                State::Before | State::First | State::Next | State::After if white(b) => {
                    self.step()
                }
                State::Before if b == b'[' => {
                    self.step();
                    self.state = State::First;
                }
                State::Before => {
                    self.state = State::Failed;
                    return Err(Failed::NotArray);
                }
                State::First if b == b']' => {
                    self.step();
                    self.state = State::After;
                }
                State::First | State::Next if b == b',' || b == b']' => {
                    return Err(self.syntax("expected a value"));
                }
                State::First | State::Next => {
                    self.drop_read();
                    self.state = State::Item;
                    (self.depth, self.in_text, self.escaped) = (0, false, false);
                }
                State::After => return Err(self.syntax("unexpected text after the value")),
                State::Item => {
                    if let Some(item) = self.scan(b)? {
                        return Ok(Some(item));
                    }
                }
                State::Failed => unreachable!("handled above"),
            }
            if self.state != State::Item {
                self.drop_read();
            }
        }
    }

    /// One byte `b` of an item: its text, when `b` ends it.
    fn scan(&mut self, b: u8) -> Result<Option<String>, Failed> {
        if self.at >= self.max_bytes {
            self.state = State::Failed;
            return Err(Failed::Json(Error::TooLarge(self.max_bytes)));
        }
        if self.in_text {
            match (self.escaped, b) {
                (true, _) => self.escaped = false,
                (false, b'\\') => self.escaped = true,
                (false, b'"') => self.in_text = false,
                _ => {}
            }
        } else {
            match b {
                b'"' => self.in_text = true,
                b'[' | b'{' => self.depth += 1,
                b']' | b'}' if self.depth > 0 => self.depth -= 1,
                b',' | b']' if self.depth == 0 => {
                    let text = self.buf[..self.at].trim_ascii_end().to_vec();
                    self.state = if b == b',' { State::Next } else { State::After };
                    self.step();
                    self.drop_read();
                    return match String::from_utf8(text) {
                        Ok(text) => Ok(Some(text)),
                        Err(_) => Err(self.syntax("the text is not UTF-8")),
                    };
                }
                _ => {}
            }
        }
        self.step();
        Ok(None)
    }

    /// No byte is left to scan.
    fn at_end(&mut self) -> Result<Option<String>, Failed> {
        if !self.ended || self.state == State::After {
            return Ok(None);
        }
        let message = match self.state {
            State::Item if self.in_text => "the text ends inside a string",
            State::Item => "expected `,` or `]` in an array",
            _ => "the text ends where a value should be",
        };
        Err(self.syntax(message))
    }
}

#[cfg(test)]
mod tests {
    use super::{Failed, Items};

    /// Every item of `text`, fed in pieces of `size` bytes, or the error.
    fn read(text: &str, size: usize) -> Result<Vec<String>, Failed> {
        let mut items = Items::new(20);
        let mut pieces = text.as_bytes().chunks(size);
        let mut out = Vec::new();
        loop {
            match items.next_item()? {
                Some(item) => out.push(item),
                None if items.done() => return Ok(out),
                None => match pieces.next() {
                    Some(p) => items.feed(p),
                    None => items.end(),
                },
            }
        }
    }

    #[test]
    fn items_come_whole_whatever_the_pieces() {
        let text = " [1, \"a,]\\\"\" , {\"b\": [2, {}]}, [ ], true ] \n";
        let want = ["1", "\"a,]\\\"\"", "{\"b\": [2, {}]}", "[ ]", "true"];
        for size in 1..=text.len() {
            assert_eq!(read(text, size).unwrap(), want, "pieces of {size}");
        }
        assert_eq!(read("[]", 1).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn text_that_is_not_one_array_fails() {
        let syntax = |text: &str| match read(text, 3) {
            Err(Failed::Json(super::Error::Syntax { message, .. })) => message,
            other => panic!("{text}: {other:?}"),
        };
        assert_eq!(read("{\"a\": 1}", 2), Err(Failed::NotArray));
        assert_eq!(syntax(""), "the text ends where a value should be");
        assert_eq!(syntax("[1,]"), "expected a value");
        assert_eq!(syntax("[1, 2"), "expected `,` or `]` in an array");
        assert_eq!(syntax("[\"ab"), "the text ends inside a string");
        assert_eq!(syntax("[1] 2"), "unexpected text after the value");
        let long = format!("[\"{}\"]", "x".repeat(30));
        assert_eq!(
            read(&long, 4),
            Err(Failed::Json(super::Error::TooLarge(20)))
        );
    }
}
