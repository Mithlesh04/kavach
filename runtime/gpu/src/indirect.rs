// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Draws a list of commands says (spec 15.7): each command five words,
//! as `wgpu::util::DrawIndexedIndirectArgs` lays them out. The GPU reads
//! them where they are, all in one draw where it can (`wgpu` draws them
//! one by one where it can't). A GPU that can't read draws from its
//! memory, or can't start them at an instance other than 0, gets them
//! read back and drawn one by one from the CPU: the same picture. A draw
//! without indices draws the numbers 0, 1, 2, … as its indices.

use crate::Gpu;
use std::ops::Range;
use std::sync::Mutex;

/// The words of one command: count, instances, first, base and first
/// instance.
pub(crate) const WIDTH: usize = 5;

/// How a draw's commands are drawn.
pub(crate) enum Commands {
    /// By the GPU, from the bytes `at` of `buffer`: `n` commands.
    Gpu(wgpu::Buffer, Range<u64>, u32),
    /// One by one from the CPU: each its indices, base and instances.
    Cpu(Vec<Direct>),
}

/// One command drawn from the CPU: its indices, base and instances.
pub(crate) type Direct = (Range<u32>, i32, Range<u32>);

#[cfg(test)]
thread_local! {
    /// For tests: draw commands from the CPU on any GPU.
    pub(crate) static FROM_CPU: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether GPU `g` reads draws from its own memory, starting them at
/// any instance.
pub(crate) fn on_gpu(g: &Gpu) -> bool {
    #[cfg(test)]
    if FROM_CPU.with(std::cell::Cell::get) {
        return false;
    }
    let flags = g.adapter.get_downlevel_capabilities().flags;
    flags.contains(wgpu::DownlevelFlags::INDIRECT_EXECUTION)
        && (g.device.features()).contains(wgpu::Features::INDIRECT_FIRST_INSTANCE)
}

/// The commands of `words` drawn from the CPU, against `corners` indices
/// and, when the pipeline takes an instance, `instances` instances: one
/// past either end draws nothing, as the GPU leaves it (spec 15.7).
pub(crate) fn direct(words: &[u32], corners: u32, instances: Option<u32>) -> Vec<Direct> {
    let (commands, _) = words.as_chunks::<WIDTH>();
    let within = |first: u32, n: u32, end: u32| u64::from(first) + u64::from(n) <= u64::from(end);
    (commands.iter())
        .filter(|[count, times, first, _, from]| {
            *count > 0
                && *times > 0
                && within(*first, *count, corners)
                && instances.is_none_or(|end| within(*from, *times, end))
        })
        .map(|[count, times, first, base, from]| {
            (
                *first..first + count,
                *base as i32,
                *from..from.saturating_add(*times),
            )
        })
        .collect()
}

/// The words of a list of commands read back from the GPU.
pub(crate) fn read_back(kept: &crate::Resident) -> Vec<u32> {
    let mut bytes = vec![0u8; kept.bytes()];
    let _ = crate::read(kept, &mut bytes);
    let (words, _) = bytes.as_chunks::<4>();
    words.iter().map(|b| u32::from_le_bytes(*b)).collect()
}

/// The numbers kept as indices, each device's: 0, 1, 2, …
static NUMBERS: Mutex<Vec<(usize, wgpu::Buffer)>> = Mutex::new(Vec::new());

/// The first `n` numbers from 0, as indices on GPU `g`, for a draw of
/// commands without indices (spec 15.7): the buffer and its bytes.
pub(crate) fn numbers(g: &Gpu, n: u32) -> (wgpu::Buffer, Range<u64>) {
    let bytes = 4 * u64::from(n.max(1));
    let mut all = NUMBERS.lock().unwrap_or_else(|e| e.into_inner());
    let at = all.iter().position(|(d, _)| *d == g.index);
    if let Some(k) = at
        && all[k].1.size() >= bytes
    {
        return (all[k].1.clone(), 0..bytes);
    }
    let size = n.max(1024).next_power_of_two();
    let words: Vec<u8> = (0..size).flat_map(u32::to_le_bytes).collect();
    let buffer = g.init(&words, wgpu::BufferUsages::INDEX);
    match at {
        Some(k) => all[k].1 = buffer.clone(),
        None => all.push((g.index, buffer.clone())),
    }
    (buffer, 0..bytes)
}

/// Records the draws of `commands` in `pass`, whose pipeline, vertices
/// and indices are set.
pub(crate) fn draw(pass: &mut wgpu::RenderPass<'_>, commands: Commands) {
    match commands {
        Commands::Gpu(buffer, at, n) => pass.multi_draw_indexed_indirect(&buffer, at.start, n),
        Commands::Cpu(each) => {
            for (indices, base, instances) in each {
                pass.draw_indexed(indices, base, instances);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FROM_CPU, direct};
    use crate::render::{Draw, Items::Words, picture, pipeline};

    /// A corner moved right by its instance's `dx`, painted red.
    const MOVED: &str = "// draw f f | f | 0
struct VIn { @location(0) x: f32, @location(1) y: f32, @location(2) dx: f32 }
struct VOut { @builtin(position) position: vec4<f32> }
@vertex
fn vs_main(a: VIn) -> VOut {
    var o: VOut;
    o.position = vec4<f32>(a.x + a.dx, a.y, 0.0, 1.0);
    return o;
}
@fragment
fn fs_main(i: VOut) -> @location(0) vec4<f32> { return vec4<f32>(1.0, 0.0, 0.0, 1.0); }
@fragment
fn fs_mask(i: VOut) -> @location(0) vec4<f32> { return vec4<f32>(1.0, 0.0, 0.0, 1.0); }
";

    /// Which of 4 pixels in a row are red after `commands`, from the GPU
    /// and from the CPU, with `indices` when given: square 0 covers
    /// pixel 0 and square 1 pixel 1, instance 1 moves two pixels right.
    fn drawn(indices: Option<&[u32]>, commands: &[u32]) -> [[bool; 4]; 2] {
        let square = |x0: f32| {
            let x1 = x0 + 0.5;
            [x0, -1.0, x1, -1.0, x1, 1.0, x0, -1.0, x1, 1.0, x0, 1.0]
        };
        let vertices: Vec<u32> = (square(-1.0).into_iter().chain(square(-0.5)))
            .map(f32::to_bits)
            .collect();
        let instances = [0.0f32.to_bits(), 1.0f32.to_bits()];
        let p = pipeline(MOVED).expect("a layout");
        [false, true].map(|from_cpu| {
            FROM_CPU.with(|f| f.set(from_cpu));
            let draw = Draw {
                pipeline: p,
                parts: (Words(&vertices), Words(&instances), &[]),
                textures: &[],
                indices: indices.map(Words),
                lists: &[],
                commands: Some(Words(commands)),
            };
            let pixels = picture(vec![draw], (4, 1)).expect("drawn");
            FROM_CPU.with(|f| f.set(false));
            let red: Vec<bool> = pixels.iter().map(|p| *p == [255, 0, 0, 255]).collect();
            red.try_into().expect("4 pixels")
        })
    }

    #[test]
    fn commands_draw_the_same_from_the_gpu_and_the_cpu() {
        if !crate::available() {
            eprintln!("no GPU: skipped");
            return;
        }
        let plain = [
            6, 1, 6, 0, 1, // square 1, instance 1: pixel 3
            6, 1, 0, 0, 0, // square 0, instance 0: pixel 0
            6, 1, 12, 0, 0, // past the 12 vertices
            6, 0, 6, 0, 0, // no instances
            6, 1, 0, 0, 2, // past the 2 instances
        ];
        let want = [true, false, false, true];
        assert_eq!(drawn(None, &plain), [want, want]);
        let six = [0, 1, 2, 3, 4, 5];
        let indexed = [
            6, 1, 0, 6, 0, // square 1 by its base: pixel 1
            6, 1, 0, 0, 1, // square 0, instance 1: pixel 2
            7, 1, 0, 0, 0, // past the 6 indices
        ];
        let want = [false, true, true, false];
        assert_eq!(drawn(Some(&six), &indexed), [want, want]);
    }

    #[test]
    fn a_command_past_its_lists_draws_nothing() {
        let words = [
            6, 1, 0, 0, 2, // six corners of instance 2
            3, 2, 3, 4, 0, // three corners from 3, moved by 4, instances 0 and 1
            0, 1, 0, 0, 0, // no corners
            3, 0, 0, 0, 0, // no instances
            4, 1, 3, 0, 0, // corners 3 to 6: past the 6
            3, 1, 0, 0, 3, // instance 3: past the 3
            3, 1, 0, 0, 7, // and an unfinished one
        ];
        let drawn = direct(&words[..words.len() - 1], 6, Some(3));
        assert_eq!(drawn, [(0..6, 0, 2..3), (3..6, 4, 0..2)]);
    }

    #[test]
    fn with_no_instance_any_instances_draw() {
        assert_eq!(
            direct(&[3, 5, 0, -1i32 as u32, 9], 3, None),
            [(0..3, -1, 9..14)]
        );
        let huge = [1, u32::MAX, u32::MAX, 0, 1];
        assert!(direct(&huge, 3, None).is_empty(), "past the corners");
        assert!(direct(&[1, u32::MAX, 0, 0, 1], 3, Some(u32::MAX)).is_empty());
    }
}
