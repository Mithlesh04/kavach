// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.gpu`'s drawing in native code (spec 14.24, decision 0106), from
//! `kavach_runtime_gpu::draw`, by number, as the interpreter does
//! (`compiler/interp/src/std_gpu.rs`). The window comes from
//! `kavach_runtime_window`. An entry of its own, so only a program that
//! draws links it (decision 0024).

use crate::heap::{release, slots};
use crate::rt_errors::set_error;
use kavach_kir::{RtOp, Shape};
use kavach_runtime_gpu::{draw, render};
use kavach_runtime_window as win;

/// Leaves `why` as a `GpuError.Unavailable` for `kv_take_error`, or
/// `Lost` when the GPU was lost (spec 14.24.6).
pub(crate) fn fail(why: &str) -> i64 {
    fail_as(kavach_runtime_gpu::lost::variant(why), why)
}

/// Leaves `why` as a `GpuError` of `variant` for `kv_take_error`.
fn fail_as(variant: &str, why: &str) -> i64 {
    if let Some(ty) = crate::shapes::find_union("GpuError", "Unavailable") {
        let text = crate::shapes::new_text(why, crate::heap::first_of(&Shape::Str));
        set_error(crate::rt_json::new_variant(ty, variant, &[text as u64]));
    }
    0
}

/// Window `n`'s size now, in pixels.
fn size(n: i64) -> (u32, u32) {
    let (w, h) = win::size(n);
    let fit = |v: i64| u32::try_from(v).unwrap_or(0);
    (fit(w), fit(h))
}

/// The whole numbers of list `list` (owned), let go.
fn ints(list: i64) -> Vec<i64> {
    let all = slots(list).iter().map(|s| *s as i64).collect();
    release(list);
    all
}

// `a` is a window, screen or frame number; `b` the screen's window, or
// the list of colors (owned) for `DrawClear`.
crate::rt_data::entry!(kv_rt_draw, |op, a, b, c, _code, line| {
    // A fake window's screen draws nothing (spec 11.2, 11.5).
    if let Some(v) = crate::rt_fake_window::draw_op(op, a, b, c, _code, line) {
        return v;
    }
    let fit = |v: i64| u32::try_from(v).unwrap_or(0);
    match op {
        // `a` the window, `b` the samples a pixel and the present mode
        // (spec 14.24.2).
        // A window drawn with pixels can't get a screen (spec 14.22.5).
        RtOp::DrawScreen => {
            if !win::may_draw_with_gpu(a) {
                crate::rt::panic_with(win::SCREEN_AFTER_PIXELS, line);
            }
            let made = draw::screen_on(a, size(a), b);
            if made.is_ok() {
                win::drawn_with_gpu(a);
            }
            made.unwrap_or_else(|why| fail(&why))
        }
        // `a` the list (owned) of width, height, samples and format.
        RtOp::DrawCanvas => {
            let s = ints(a);
            let part = |k: usize| fit(s.get(k).copied().unwrap_or(0));
            let format = s.get(3).copied().unwrap_or(0);
            draw::canvas(part(0), part(1), part(2), format).unwrap_or_else(|why| fail(&why))
        }
        RtOp::DrawCanvasPixels => match draw::canvas_pixels(a) {
            Ok(px) => crate::rt_bytes::new_bytes(px, crate::rt::type_of(_code)),
            Err(why) => crate::rt::panic_with(&why, line),
        },
        // The mode, format and HDR screen `a` got (spec 14.24.2).
        RtOp::DrawScreenInfo => {
            let list = crate::rt::type_of(_code);
            let item = match crate::shapes::shape(list) {
                Shape::List(t) => *t,
                _ => crate::heap::first_of(&Shape::Str),
            };
            let names = draw::screen_info(a).map(|s| crate::shapes::new_str(s, item) as u64);
            crate::heap::alloc_slots(list, 0, Vec::from(names))
        }
        // What the GPU that draws can do (spec 14.24.5).
        RtOp::DrawLimits => match kavach_runtime_gpu::features::limits() {
            Ok(l) => crate::heap::alloc_slots(
                crate::rt::type_of(_code),
                0,
                l.into_iter().map(|v| v as u64).collect(),
            ),
            Err(why) => fail(&why),
        },
        // `b` 0 blended, 1 to the nearest pixel, 2 its depths (spec 15.3).
        RtOp::DrawCanvasTexture => {
            let made = match b {
                2 => draw::canvas_depths(a),
                how => draw::canvas_texture(a, how == 1),
            };
            made.unwrap_or_else(|why| crate::rt::panic_with(&why, line))
        }
        // `a` the frame, `b` which part, `c` the values (owned).
        RtOp::DrawState => {
            draw::set_state(a, b, &ints(c));
            0
        }
        // `a` the texture, `b` the area (owned), `c` the pixels (owned).
        RtOp::DrawUpdate => {
            let area = ints(b);
            let part = |k: usize| fit(area.get(k).copied().unwrap_or(0));
            let pixels = crate::rt_bytes::list_bytes(c);
            release(c);
            let at = (part(0), part(1));
            match kavach_runtime_gpu::texture::update(a, at, (part(2), part(3)), &pixels) {
                Ok(()) => 0,
                Err(why) => crate::rt::panic_with(&why, line),
            }
        }
        // A kernel's `store` on the CPU (spec 15.7).
        RtOp::DrawStore => match kavach_runtime_gpu::texture::store(a, b, c) {
            Ok(()) => 0,
            Err(why) => crate::rt::panic_with(&why, line),
        },
        RtOp::DrawCompressed => {
            let edges = kavach_runtime_gpu::texture::Edges::of(b);
            let made = crate::rt_bytes::with_bytes(a, |file| {
                kavach_runtime_gpu::texture::compressed(file, edges)
            });
            release(a);
            match made {
                Ok((n, w, h)) => crate::heap::alloc_slots(
                    crate::rt::type_of(_code),
                    0,
                    vec![n as u64, u64::from(w), u64::from(h)],
                ),
                Err((variant, why)) => fail_as(variant, &why),
            }
        }
        RtOp::DrawFrame => {
            let (w, h) = size(b);
            draw::frame(a, w, h).unwrap_or_else(|why| fail(&why))
        }
        RtOp::DrawClear => {
            let rgb: Vec<f64> = slots(b).iter().map(|s| f64::from_bits(*s)).collect();
            release(b);
            let part = |i: usize| rgb.get(i).copied().unwrap_or(0.0);
            let opacity = rgb.get(3).copied().unwrap_or(1.0);
            draw::clear(a, [part(0), part(1), part(2), opacity]);
            0
        }
        RtOp::DrawShow => {
            draw::show(a);
            crate::rt_gpu::shown(a);
            0
        }
        RtOp::DrawDropFrame => {
            draw::drop_frame(a);
            crate::rt_gpu::shown(a);
            0
        }
        // `a` and `b` are the gpu fns, as closures; `c` the module's text.
        RtOp::DrawPipeline => {
            release(a);
            release(b);
            let text = crate::shapes::with_str(c, str::to_string);
            release(c);
            match kavach_runtime_gpu::render::pipeline(&text) {
                Ok(n) => n,
                Err(why) => crate::rt::panic_with(&why, line),
            }
        }
        // `a` the list (owned) of width, height, channels, 1 for nearest
        // the edges' number, layers and 1 for mipmaps; the pixels in list
        // `b` (owned).
        RtOp::DrawTexture => {
            let s = ints(a);
            let part = |k: usize| fit(s.get(k).copied().unwrap_or(0));
            let pixels = crate::rt_bytes::list_bytes(b);
            release(b);
            let sampling = kavach_runtime_gpu::texture::Sampling {
                nearest: part(3) == 1,
                edges: kavach_runtime_gpu::texture::Edges::of(s.get(4).copied().unwrap_or(0)),
            };
            kavach_runtime_gpu::texture::texture_of(
                (part(0), part(1), part(5).max(1)),
                &pixels,
                part(2),
                sampling,
                part(6) == 1,
            )
            .unwrap_or_else(|why| fail(&why))
        }
        RtOp::DrawDropTexture => {
            kavach_runtime_gpu::texture::drop_texture(a);
            0
        }
        // `a` is the frame, `b` the pipeline, `c` the tuple of vertices,
        // instances, shared value, textures, indices and commands.
        RtOp::DrawDraw => {
            let parts = slots(c).to_vec();
            // A list kept in GPU memory is drawn from there, and one drawn
            // first is sent there and kept, so drawing it again unchanged
            // sends nothing (spec 15.7); any other goes as words.
            let kept = [
                crate::rt_gpu::for_draw(parts[0] as i64, a),
                crate::rt_gpu::for_draw(parts[1] as i64, a),
            ];
            let words = |k: usize| match kept[k] {
                Some(_) => Vec::new(),
                None => list_words(parts[k] as i64),
            };
            let (vw, iw) = (words(0), words(1));
            // The shared value's lists are drawn where they are kept, as
            // vertices are (spec 15.3).
            let (shared, lists) = shared_parts(parts[2] as i64);
            let kept_lists: Vec<_> = (lists.iter())
                .map(|l| crate::rt_gpu::for_draw(*l, a))
                .collect();
            let sent: Vec<Vec<u32>> = (lists.iter().zip(&kept_lists))
                .map(|(l, k)| match k {
                    Some(_) => Vec::new(),
                    None => list_words(*l),
                })
                .collect();
            let lists: Vec<render::Items> = (kept_lists.iter().zip(&sent))
                .map(|(k, w)| match k {
                    Some(r) => render::Items::Kept(r),
                    None => render::Items::Words(w),
                })
                .collect();
            let vertices = match &kept[0] {
                Some(r) => render::Items::Kept(r),
                None => render::Items::Words(&vw),
            };
            let instances = match &kept[1] {
                Some(r) => render::Items::Kept(r),
                None => render::Items::Words(&iw),
            };
            // Each texture's number, its first field.
            let textures: Vec<i64> = (crate::heap::items_of(parts[3] as i64).iter())
                .map(|t| slots(*t as i64)[0] as i64)
                .collect();
            // The indices, when given: `none` is 0. Kept ones are checked
            // here, once until they change.
            let ix = parts[4] as i64;
            let kept_ix = (ix != 0).then(|| crate::rt_gpu::for_draw(ix, a)).flatten();
            let checked = match &kept_ix {
                Some(_) => {
                    let n = crate::heap::list_len_items_pub(parts[0] as i64);
                    crate::rt_gpu::check_indices(ix, n)
                }
                None => Ok(()),
            };
            if let Err(why) = checked {
                release(c);
                crate::rt::panic_with(&why, line);
            }
            let ix_words = (ix != 0 && kept_ix.is_none()).then(|| list_words(ix));
            let indices = match &kept_ix {
                Some(r) => Some(render::Items::Kept(r)),
                None => ix_words.as_deref().map(render::Items::Words),
            };
            // The commands, when given (spec 15.7): kept, as the vertices.
            let cm = parts[5] as i64;
            let kept_cm = (cm != 0).then(|| crate::rt_gpu::for_draw(cm, a)).flatten();
            let cm_words = (cm != 0 && kept_cm.is_none()).then(|| list_words(cm));
            let commands = match &kept_cm {
                Some(r) => Some(render::Items::Kept(r)),
                None => cm_words.as_deref().map(render::Items::Words),
            };
            let drawn = draw::draw(
                a,
                render::Draw {
                    pipeline: b,
                    parts: (vertices, instances, &shared),
                    textures: &textures,
                    indices,
                    lists: &lists,
                    commands,
                },
            );
            release(c);
            if let Err(why) = drawn {
                crate::rt::panic_with(&why, line);
            }
            0
        }
        _ => {
            draw::close(a);
            0
        }
    }
});

/// Shared value `record`'s words: its numbers, then the lengths of the
/// lists it holds (spec 15.3); and those lists. None for `none` (0).
fn shared_parts(record: i64) -> (Vec<u32>, Vec<i64>) {
    let (mut words, mut lists) = (Vec::new(), Vec::new());
    if record == 0 {
        return (words, lists);
    }
    for (i, s) in slots(record).iter().enumerate() {
        let t = crate::shapes::slot_type(record, i);
        match crate::heap::shape(t) {
            Shape::List(_) => lists.push(*s as i64),
            _ => words.push(crate::rt_gpu::word(*s, t)),
        }
    }
    let lengths = lists
        .iter()
        .map(|l| crate::heap::list_len_items_pub(*l) as u32);
    words.extend(lengths);
    (words, lists)
}

/// A list of records as the GPU reads it: each item's fields, one word
/// each, item after item.
fn list_words(list: i64) -> Vec<u32> {
    let item = crate::flat::item_type(crate::heap::obj(list).ty());
    let n = crate::heap::list_len_items_pub(list);
    crate::rt_gpu::with_kernel_bytes(list, item, n, |bytes| {
        let (words, _) = bytes.as_chunks::<4>();
        words.iter().map(|b| u32::from_le_bytes(*b)).collect()
    })
}
