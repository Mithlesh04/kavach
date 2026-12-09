// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.video` in the interpreter (spec 14.38), from
//! `kavach_runtime_video`, as native code does: encoders and decoders
//! by number, and each decoded picture made a texture.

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
        if name.starts_with("decode") || matches!(name, "picture_id" | "drop_decoder_id") {
            return self.video_decoding(name, int(0), args);
        }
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

impl<'a> Interp<'a> {
    /// `video.decoder_id`, `decode_id`, `decode_finish_id`, `picture_id`
    /// and `drop_decoder_id`, for decoder `n` (or codec `n`).
    fn video_decoding(&mut self, name: &str, n: i64, args: &[Value<'a>]) -> Eval<'a> {
        let made = match name {
            "decoder_id" => {
                let codec = if n == 1 {
                    video::Codec::Av1
                } else {
                    video::Codec::H264
                };
                video::decoder(codec).map(|d| vec![d])
            }
            "decode_id" => {
                let place: Vec<i64> = match args.get(2) {
                    Some(Value::List(items)) => (items.iter())
                        .map(|v| match v {
                            Value::Int(k, _) => i64::try_from(*k).unwrap_or(0),
                            _ => 0,
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                let at = place.first().copied().unwrap_or(0);
                let key = place.get(1) == Some(&1);
                match args.get(1) {
                    Some(Value::Bytes(data)) => video::decode(n, data, at, key),
                    _ => Err(video::Fault::Bad("no packet".into())),
                }
            }
            "decode_finish_id" => video::finish_decoding(n),
            "picture_id" => match video::picture(n) {
                Some((w, h, px)) => kavach_runtime_gpu::texture::texture_of(
                    (w, h, 1),
                    &px,
                    4,
                    Default::default(),
                    false,
                )
                .map(|t| vec![t])
                .map_err(video::Fault::Unavailable),
                None => Err(video::Fault::Unavailable("no picture waits".into())),
            },
            _ => {
                video::drop_decoder(n);
                return Ok(Value::Unit);
            }
        };
        let info = match made {
            Ok(info) => info,
            Err(fault) => {
                let (variant, why) = fault.parts();
                let reason = self.str_value(&why);
                return Err(Flow::Fail(self.builtin_variant(
                    "VideoError",
                    variant,
                    vec![("reason", reason)],
                )));
            }
        };
        if matches!(name, "decoder_id" | "picture_id") {
            return Ok(Value::Int(i128::from(info[0]), Prim::Int));
        }
        let all: Vec<_> = (info.iter())
            .map(|v| Value::Int(i128::from(*v), Prim::Int))
            .collect();
        Ok(Value::List(Rc::new(all.into())))
    }
}
