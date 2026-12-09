// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.video` in the interpreter (spec 14.38), from
//! `kavach_runtime_video`, as native code does: encoders by number.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_checker::Prim;
use kavach_runtime_video as video;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `video.encoder_id`, `encode_id`, `finish_id` and the rest, with
    /// every argument given.
    pub(crate) fn video_call(&mut self, name: &str, args: &[Value<'a>]) -> Eval<'a> {
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => i64::try_from(*n).unwrap_or(0),
            _ => 0,
        };
        let fit = |v: i64| u32::try_from(v).unwrap_or(0);
        let made = match name {
            "encoder_id" => {
                let size: Vec<i64> = match args.get(1) {
                    Some(Value::List(items)) => (items.iter())
                        .map(|v| match v {
                            Value::Int(n, _) => i64::try_from(*n).unwrap_or(0),
                            _ => 0,
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                let part = |k: usize| fit(size.get(k).copied().unwrap_or(0));
                let codec = if int(0) == 1 {
                    video::Codec::Av1
                } else {
                    video::Codec::H264
                };
                video::encoder(codec, part(0), part(1), part(2)).map(|n| vec![n])
            }
            "aac_encoder_id" => video::aac_encoder(fit(int(0)), fit(int(1))).map(|n| vec![n]),
            "encode_id" => match args.get(1) {
                Some(Value::Bytes(px)) => video::encode(int(0), px),
                _ => Err("no picture".into()),
            },
            "aac_encode_id" => video::aac_encode(int(0), &kavach_runtime_audio::samples(int(1))),
            "finish_id" => video::finish(int(0)),
            "take_id" => return Ok(Value::Bytes(video::take(int(0)).into())),
            "finished_id" => return Ok(Value::Bool(video::finished(int(0)))),
            _ => {
                video::drop_encoder(int(0));
                return Ok(Value::Unit);
            }
        };
        let info = match made {
            Ok(info) => info,
            Err(why) => {
                let reason = self.str_value(&why);
                return Err(Flow::Fail(self.builtin_variant(
                    "VideoError",
                    "Unavailable",
                    vec![("reason", reason)],
                )));
            }
        };
        if name.ends_with("encoder_id") {
            return Ok(Value::Int(i128::from(info[0]), Prim::Int));
        }
        let all: Vec<_> = (info.iter())
            .map(|v| Value::Int(i128::from(*v), Prim::Int))
            .collect();
        Ok(Value::List(Rc::new(all.into())))
    }
}
