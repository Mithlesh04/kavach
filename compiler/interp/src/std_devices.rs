// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What is connected to the machine (spec 14.17, 14.18): the clipboard
//! (text and pictures) and serial ports, each behind its capability;
//! under `kavach test` the clipboard is a fake and no port is connected.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_checker::Prim;
use kavach_kir::RtOp;

impl<'a> Interp<'a> {
    /// Serial ports (spec 14.18), by the port's number: `op` is the
    /// catalog's for the function called.
    pub(crate) fn devices_call(&mut self, op: RtOp, args: &[Value<'a>]) -> Eval<'a> {
        use kavach_runtime_core::serial::{self, DevError};
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => (*n).clamp(i64::MIN as i128, i64::MAX as i128) as i64,
            _ => 0,
        };
        let path = || match args.first() {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        // Under `kavach test` no port is reached (spec 11.8): none is
        // connected, so none opens.
        let faked = self.faking("Serial");
        let done = match op {
            RtOp::SerialPorts if faked => return Ok(Value::List(std::rc::Rc::default())),
            RtOp::SerialPorts => {
                let names = serial::ports().iter().map(|n| self.str_value(n)).collect();
                return Ok(Value::List(std::rc::Rc::new(names)));
            }
            RtOp::SerialClose => {
                if !faked {
                    serial::close(int(0));
                }
                return Ok(Value::Unit);
            }
            RtOp::SerialOpen if faked => Err(DevError::NotFound(path())),
            RtOp::SerialOpen => {
                serial::open(&path(), int(1)).map(|id| Value::Int(id as i128, Prim::Int))
            }
            _ if faked => Err(DevError::Failed(String::new(), "the port is closed".into())),
            RtOp::SerialRead => serial::read(int(0), int(1)).map(|b| Value::Bytes(b.into())),
            _ => {
                let data = match args.get(1) {
                    Some(Value::Bytes(b)) => b.to_vec(),
                    _ => Vec::new(),
                };
                serial::write(int(0), &data).map(|()| Value::Unit)
            }
        };
        done.map_err(|e| {
            let text = |s: &str| self.str_value(s);
            let error = match e {
                DevError::NotFound(path) => {
                    self.builtin_variant("DeviceError", "NotFound", vec![("path", text(&path))])
                }
                DevError::Denied(path) => {
                    self.builtin_variant("DeviceError", "Denied", vec![("path", text(&path))])
                }
                DevError::Failed(path, why) => self.builtin_variant(
                    "DeviceError",
                    "Failed",
                    vec![("path", text(&path)), ("reason", text(&why))],
                ),
            };
            Flow::Fail(error)
        })
    }

    /// `clipboard.read_text()`, `write_text(text)`, `read_image_id()`,
    /// `write_image_id(width, height, pixels)`, `read_html_id()`,
    /// `write_html(html, text)` and `read_files_id()` (spec 14.17): the
    /// system's clipboard, or under `kavach test` the case's fake one. A
    /// picture read is kept by `std.image`'s runtime and given as its
    /// number, -1 when there is none; HTML and files are empty for none.
    pub(crate) fn clipboard_call(&mut self, name: &str, args: &[Value<'a>]) -> Eval<'a> {
        use crate::fakes::Clip;
        use kavach_runtime_core::clipboard::{self, ClipError};
        let size = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => usize::try_from(*n).unwrap_or(0),
            _ => 0,
        };
        let text_at = |i: usize| match args.get(i) {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        // Under `kavach test`, always the case's or the test's fake (11.5,
        // 11.8): a test never reads or changes the real clipboard.
        let fake = self.fake.clone().filter(|_| self.faking("Clipboard"));
        let put = |clip: Clip| {
            if let Some(w) = &fake {
                w.borrow_mut().clipboard = Some(clip);
            }
        };
        if matches!(name, "write_text" | "write_html" | "write_image_id") {
            self.dry_note(
                &format!("clipboard.{}", name.trim_end_matches("_id")),
                "…",
                None,
            );
        }
        let held = || fake.as_ref().map(|w| w.borrow().clipboard.clone());
        let done = match name {
            "read_text" => match held() {
                Some(Some(Clip::Text(text) | Clip::Html(_, text))) => Ok(text),
                Some(_) => Err(ClipError::Empty),
                None => clipboard::read_text(),
            }
            .map(|text| self.str_value(&text)),
            "write_text" => {
                let text = text_at(0);
                if fake.is_some() {
                    put(Clip::Text(text));
                    Ok(Value::Unit)
                } else {
                    clipboard::write_text(&text).map(|()| Value::Unit)
                }
            }
            "read_image_id" => match held() {
                Some(Some(Clip::Picture(picture))) => Ok(Some(picture)),
                Some(_) => Ok(None),
                None => clipboard::read_image(),
            }
            .map(|picture| {
                let kept = picture.map_or(-1, |(width, height, rgba)| {
                    let fit = |v: usize| u32::try_from(v).unwrap_or(0);
                    let (width, height) = (fit(width), fit(height));
                    kavach_runtime_image::keep(kavach_runtime_image::Image {
                        width,
                        height,
                        rgba,
                    })
                });
                Value::Int(i128::from(kept), Prim::Int)
            }),
            "read_html_id" => match held() {
                Some(Some(Clip::Html(html, _))) => Ok(Some(html)),
                Some(_) => Ok(None),
                None => clipboard::read_html(),
            }
            .map(|html| self.str_value(&html.unwrap_or_default())),
            "write_html" => {
                let (html, text) = (text_at(0), text_at(1));
                if fake.is_some() {
                    put(Clip::Html(html, text));
                    Ok(Value::Unit)
                } else {
                    clipboard::write_html(&html, &text).map(|()| Value::Unit)
                }
            }
            // The fake holds no files: nothing in Kavach puts them there.
            "read_files_id" => match held() {
                Some(_) => Ok(None),
                None => clipboard::read_files(),
            }
            .map(|paths| {
                let paths = paths.unwrap_or_default();
                let paths = paths.iter().map(|p| self.str_value(p)).collect();
                Value::List(std::rc::Rc::new(paths))
            }),
            _ => {
                let rgba = match args.get(2) {
                    Some(Value::Bytes(b)) => b.to_vec(),
                    _ => Vec::new(),
                };
                let (width, height) = (size(0), size(1));
                if fake.is_some() {
                    put(Clip::Picture((width, height, rgba)));
                    Ok(Value::Unit)
                } else {
                    clipboard::write_image(width, height, &rgba).map(|()| Value::Unit)
                }
            }
        };
        done.map_err(|e| {
            let error = match e {
                ClipError::Empty => self.builtin_variant("ClipboardError", "Empty", Vec::new()),
                ClipError::Unavailable(why) => {
                    let reason = vec![("reason", self.str_value(&why))];
                    self.builtin_variant("ClipboardError", "Unavailable", reason)
                }
            };
            Flow::Fail(error)
        })
    }
}
