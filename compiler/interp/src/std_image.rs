// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.image` in the interpreter (spec 14.29), from
//! `kavach_runtime_image`, as native code does.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_checker::Prim;
use kavach_runtime_image as image;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `image.decode_id`, `frames_id`, `size_id`, `pixels_id`,
    /// `decode_float_id`, `float_pixels_id`, `decode16_id`,
    /// `header_size_id` and `png_id`.
    pub(crate) fn image_call(&mut self, name: &str, args: &[Value<'a>], span: Span) -> Eval<'a> {
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => *n as i64,
            _ => 0,
        };
        let bytes = |i: usize| match args.get(i) {
            Some(Value::Bytes(b)) => Rc::clone(b),
            _ => Rc::new(Vec::new()),
        };
        let ints = |all: &[i64]| {
            let all: Vec<_> = all
                .iter()
                .map(|v| Value::Int(i128::from(*v), Prim::Int))
                .collect();
            Value::List(Rc::new(all.into()))
        };
        Ok(match name {
            "decode_id" => match image::decode_kept(&bytes(0), int(1), int(2)) {
                Ok(n) => Value::Int(i128::from(n), Prim::Int),
                Err(why) => return Err(self.bad_image(&why)),
            },
            "frames_id" => match image::frames_kept(&bytes(0), int(1)) {
                Ok(kept) => ints(&kept[..]),
                Err(why) => return Err(self.bad_image(&why)),
            },
            "size_id" => {
                let (w, h) = image::size(int(0));
                ints(&[w, h][..])
            }
            "pixels_id" => Value::Bytes(image::take_pixels(int(0)).into()),
            "decode_float_id" => match image::decode_float_kept(&bytes(0), int(1)) {
                Ok(kept) => ints(&kept[..]),
                Err(why) => return Err(self.bad_image(&why)),
            },
            "float_pixels_id" => {
                let all = image::take_float_pixels(int(0)).into_iter();
                Value::List(Rc::new(all.map(Value::Float32).collect::<Vec<_>>().into()))
            }
            "header_size_id" => match image::size_of(&bytes(0)) {
                Ok((w, h)) => ints(&[i64::from(w), i64::from(h)][..]),
                Err(why) => return Err(self.bad_image(&why)),
            },
            "decode16_id" => match image::decode16_kept(&bytes(0), int(1)) {
                Ok(n) => Value::Int(i128::from(n), Prim::Int),
                Err(why) => return Err(self.bad_image(&why)),
            },
            _ => {
                let fit = |v: i64| u32::try_from(v).unwrap_or(0);
                match image::png(fit(int(0)), fit(int(1)), &bytes(2)) {
                    Ok(file) => Value::Bytes(file.into()),
                    Err(why) => return Err(self.panic(why, span)),
                }
            }
        })
    }

    /// `ImageError.BadImage(reason: why)`, failing.
    fn bad_image(&self, why: &str) -> Flow<'a> {
        let reason = self.str_value(why);
        Flow::Fail(self.builtin_variant("ImageError", "BadImage", vec![("reason", reason)]))
    }
}
