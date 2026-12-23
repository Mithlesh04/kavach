// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.audio` in the interpreter (spec 14.27), from
//! `kavach_runtime_audio`, as native code does: sounds and voices by
//! number. Under `kavach test` there is no sound device.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_checker::Prim;
use kavach_runtime_audio as audio;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `audio.sound_id`, `play_id` and the rest, with every argument given.
    pub(crate) fn audio_call(&mut self, name: &str, args: &[Value<'a>]) -> Eval<'a> {
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(n, _)) => (*n).clamp(i64::MIN as i128, i64::MAX as i128) as i64,
            _ => 0,
        };
        let floats = |i: usize| -> Vec<f64> {
            match args.get(i) {
                Some(Value::List(items)) => (items.iter())
                    .map(|v| match v {
                        Value::Float(f) => *f,
                        Value::Float32(f) => f64::from(*f),
                        _ => 0.0,
                    })
                    .collect(),
                _ => Vec::new(),
            }
        };
        let number = |made: Result<i64, String>, me: &Self, variant: &str| match made {
            Ok(n) => Ok(Value::Int(i128::from(n), Prim::Int)),
            Err(why) => {
                let reason = me.str_value(&why);
                Err(Flow::Fail(me.builtin_variant(
                    "AudioError",
                    variant,
                    vec![("reason", reason)],
                )))
            }
        };
        // Under `kavach test` no sound device is reached (spec 11.8):
        // there is none, so nothing plays and nothing is heard. Sounds
        // are made, read and let go as usual: they are only numbers.
        let text = |i: usize| match args.get(i) {
            Some(Value::Str(s)) => s.to_string(),
            _ => String::new(),
        };
        let device = match name {
            "play_id" | "voice_id" | "stream_id" | "use_output_id" => Some("Audio"),
            "listen_id" | "record_id" => Some("Microphone"),
            _ => None,
        };
        if let Some(capability) = device
            && self.faking(capability)
        {
            return number(
                Err(format!("no sound device {}", self.faked_where())),
                self,
                "Unavailable",
            );
        }
        // The devices, each a name then its channels; none under
        // `kavach test`.
        if let Some((inputs, capability)) = match name {
            "outputs_id" => Some((false, "Audio")),
            "inputs_id" => Some((true, "Microphone")),
            _ => None,
        } {
            let found = match self.faking(capability) {
                true => Vec::new(),
                false => audio::devices(inputs),
            };
            let texts = (found.iter())
                .flat_map(|d| [d.name.clone(), d.channels.to_string()])
                .map(|t| self.str_value(&t))
                .collect();
            return Ok(Value::List(Rc::new(texts)));
        }
        if name == "use_output_id" {
            return match audio::use_output(&text(0)) {
                Ok(()) => Ok(Value::Unit),
                Err(why) => number(Err(why), self, "Unavailable"),
            };
        }
        // With no device, the sound clock stands at 0.
        if name == "now_id" {
            let now = if self.faking("Audio") {
                0
            } else {
                audio::now()
            };
            return Ok(Value::Int(i128::from(now), Prim::Int));
        }
        let n = int(0);
        Ok(match name {
            "sound_id" => {
                let samples = floats(0).into_iter().map(|f| f as f32).collect();
                let fit = |v: i64, top: i64| v.clamp(1, top) as u32;
                let made = audio::sound(samples, fit(int(1), 384_000), fit(int(2), 8) as u16);
                Value::Int(i128::from(made), Prim::Int)
            }
            "decode_id" => {
                let made = match args.first() {
                    Some(Value::Bytes(b)) => audio::decode(b),
                    _ => Err("no bytes".into()),
                };
                return number(made, self, "BadSound");
            }
            "info_id" => {
                let (r, c, f) = audio::info(n);
                let all = [r, c, f].map(|v| Value::Int(i128::from(v), Prim::Int));
                Value::List(Rc::new(all.to_vec().into()))
            }
            "samples_id" => {
                let all = audio::samples(n).into_iter().map(Value::Float32);
                Value::List(Rc::new(all.collect::<Vec<_>>().into()))
            }
            "drop_sound_id" => {
                audio::drop_sound(n);
                Value::Unit
            }
            "play_id" => {
                let s = floats(1);
                let part = |k: usize| s.get(k).copied().unwrap_or(0.0);
                let looped = matches!(args.get(2), Some(Value::Bool(true)));
                let at = part(2) as i64;
                return number(
                    audio::play(n, part(0), part(1), looped, at),
                    self,
                    "Unavailable",
                );
            }
            "stop_id" => {
                audio::stop(n);
                Value::Unit
            }
            "set_id" => {
                let values = floats(1);
                let part = |k: usize| values.get(k).copied().unwrap_or(0.0);
                match int(2) {
                    0 => audio::set_volume(n, part(0)),
                    1 => audio::set_pan(n, part(0)),
                    2 => audio::seek(n, part(0)),
                    _ => audio::ramp(n, part(0), part(1)),
                }
                Value::Unit
            }
            "position_id" => Value::Int(i128::from(audio::position_ms(n)), Prim::Int),
            "listen_id" => return number(audio::listen(&text(0)), self, "Unavailable"),
            "opus_encoder_id" => {
                let fit = |v: i64, top: i64| v.clamp(1, top) as u32;
                let made = audio::opus_encoder(fit(int(0), 48_000), fit(int(1), 2) as u16);
                Value::Int(i128::from(made), Prim::Int)
            }
            "opus_encode_id" => {
                let samples: Vec<f32> = floats(1).into_iter().map(|f| f as f32).collect();
                Value::Bytes(audio::opus_encode(n, &samples).into())
            }
            "opus_decoder_id" => Value::Int(i128::from(audio::opus_decoder()), Prim::Int),
            "opus_decode_id" => {
                let made = match args.get(1) {
                    Some(Value::Bytes(p)) => audio::opus_decode(n, p),
                    _ => Err("no packet".into()),
                };
                return number(made, self, "BadSound");
            }
            "drop_opus_id" => {
                audio::drop_opus(n);
                Value::Unit
            }
            "aac_decoder_id" => {
                let made = match args.first() {
                    Some(Value::Bytes(c)) => audio::aac_decoder(c),
                    _ => Err("no configuration".into()),
                };
                match made {
                    Ok(kept) => {
                        let all = kept.map(|v| Value::Int(i128::from(v), Prim::Int));
                        Value::List(Rc::new(all.to_vec().into()))
                    }
                    Err(why) => return number(Err(why), self, "BadSound"),
                }
            }
            "aac_decode_id" => {
                let made = match args.get(1) {
                    Some(Value::Bytes(p)) => audio::aac_decode(n, p),
                    _ => Err("no packet".into()),
                };
                return number(made, self, "BadSound");
            }
            "drop_aac_id" => {
                audio::drop_aac(n);
                Value::Unit
            }
            "voice_id" => {
                let s = floats(0);
                let part = |k: usize| s.get(k).copied().unwrap_or(0.0);
                return number(audio::voice(part(0), part(1)), self, "Unavailable");
            }
            "voice_room_id" => {
                return Ok(Value::Int(i128::from(audio::voice_room(int(0))), Prim::Int));
            }
            "voice_feed_id" => {
                let samples: Vec<f32> = floats(1).into_iter().map(|f| f as f32).collect();
                audio::voice_feed(int(0), &samples);
                return Ok(Value::Unit);
            }
            "stream_id" => {
                let path = match args.first() {
                    Some(Value::Str(s)) => s.to_string(),
                    _ => String::new(),
                };
                let s = floats(1);
                let part = |k: usize| s.get(k).copied().unwrap_or(0.0);
                let looped = matches!(args.get(2), Some(Value::Bool(true)));
                let made = match self.sound_file_refused(&path) {
                    Some(why) => Err(Ok(why)),
                    None => audio::stream(&path, part(0), part(1), looped),
                };
                return match made {
                    Ok(v) => number(Ok(v), self, "Unavailable"),
                    Err(Ok(why)) => number(Err(why), self, "BadSound"),
                    Err(Err(why)) => number(Err(why), self, "Unavailable"),
                };
            }
            "take_id" => Value::Int(i128::from(audio::take(n)), Prim::Int),
            "stop_listening_id" => {
                audio::stop_listening(n);
                Value::Unit
            }
            "drop_recording_id" => {
                audio::drop_recording(n);
                Value::Unit
            }
            "record_id" => {
                let seconds = match args.first() {
                    Some(Value::Float(f)) => *f,
                    _ => 0.0,
                };
                return number(audio::record(seconds, &text(1)), self, "Unavailable");
            }
            _ => Value::Bool(audio::playing(n)),
        })
    }
}
