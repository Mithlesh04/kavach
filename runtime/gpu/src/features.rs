// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the program's GPU that draws can do (spec 14.24.5): its limits,
//! and which GPU it is, so a program sees when drawing fell back to a
//! software GPU (14.24.3). And what the program's GPU has that only some
//! GPUs have (spec 15.8): `gpu.features()`, and what a kernel needs of it.

use crate::Gpu;
use crate::devices::{self, gpu, table};
use crate::listing::Kind;

/// The GPU that draws: its number, 1 when it is software, then its
/// limits in `GpuLimits`' order; or why there is none.
pub fn limits() -> Result<Vec<i64>, String> {
    let g = gpu().ok_or_else(crate::devices::no_gpu)?;
    Ok(limits_of(g, table()))
}

/// `limits` of `g`, which `table` may not hold: drawing opens a GPU ahead
/// of the table (`first.rs`), and a driver that doesn't answer in time
/// leaves the table empty (spec 15.6). Such a GPU is never software.
fn limits_of(g: &Gpu, table: &[devices::Device]) -> Vec<i64> {
    let software = (table.get(g.index)).is_some_and(|d| d.listed.kind == Kind::Software);
    let lists = g.device.features().contains(texture_lists());
    numbers(g.index, software, &g.device.limits(), lists)
}

/// What a GPU needs to read a list of textures in a fragment fn (spec
/// 15.3): binding arrays, read by an index that `wgpu` can't prove the
/// same for every pixel. Each pixel finds its own by a loop over the
/// list (`compiler/backend/wgsl/src/texture.rs`), so the index read at
/// once is the same for all, as software GPUs need.
pub(crate) fn texture_lists() -> wgpu::Features {
    wgpu::Features::TEXTURE_BINDING_ARRAY
        | wgpu::Features::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING
}

/// The most textures in a list a fragment fn reads on a GPU of `limits`
/// that reads `lists` of them, or 0 (spec 15.3).
pub(crate) fn texture_list(limits: &wgpu::Limits, lists: bool) -> u32 {
    match lists {
        true => (limits.max_binding_array_elements_per_shader_stage)
            .min(limits.max_sampled_textures_per_shader_stage),
        false => 0,
    }
}

/// Device `index`'s numbers for `GpuLimits`, from its `limits`, and
/// whether it reads `lists` of textures.
fn numbers(index: usize, software: bool, limits: &wgpu::Limits, lists: bool) -> Vec<i64> {
    let n = |v: u64| i64::try_from(v).unwrap_or(i64::MAX);
    vec![
        n(index as u64),
        i64::from(software),
        n(limits.max_texture_dimension_2d.into()),
        n(limits.max_sampled_textures_per_shader_stage.into()),
        n(limits.max_vertex_attributes.into()),
        n(limits.max_buffer_size),
        n(limits.max_storage_buffer_binding_size),
        n(limits.max_uniform_buffer_binding_size),
        n(texture_list(limits, lists).into()),
    ]
}

/// The features `GpuFeatures` lists, in its order, each with its name
/// there: subgroups, and 64-bit atomics, which need all four atomics on
/// `Int` and `UInt64` (Metal has only their `min` and `max`).
const LISTED: [(&str, wgpu::Features); 2] = [
    ("subgroups", wgpu::Features::SUBGROUP),
    (
        "atomics64",
        wgpu::Features::SHADER_INT64.union(wgpu::Features::SHADER_INT64_ATOMIC_ALL_OPS),
    ),
];

/// The features a device is opened with when its GPU has them (`device.rs`).
pub(crate) const OPTIONAL: wgpu::Features = wgpu::Features::SUBGROUP
    .union(wgpu::Features::SHADER_INT64)
    .union(wgpu::Features::SHADER_INT64_ATOMIC_ALL_OPS);

/// What the program's GPU has of `LISTED` (spec 15.8); nothing with no
/// GPU. Found once: it doesn't change while the program runs.
fn program() -> wgpu::Features {
    static FOUND: std::sync::OnceLock<wgpu::Features> = std::sync::OnceLock::new();
    *FOUND.get_or_init(|| match devices::compute_gpu() {
        Some(g) => has(g.device.features()),
        None => wgpu::Features::empty(),
    })
}

/// The features of `LISTED` that `features` holds whole.
fn has(features: wgpu::Features) -> wgpu::Features {
    (LISTED.iter())
        .filter(|(_, f)| features.contains(*f))
        .fold(wgpu::Features::empty(), |all, (_, f)| all | *f)
}

/// What the program's GPU has (spec 15.8): 1 or 0 for each of `LISTED`.
pub fn features() -> Vec<i64> {
    flags(program())
}

/// Whether the program's GPU has subgroups (spec 15.8).
pub fn subgroups() -> bool {
    program().contains(LISTED[0].1)
}

/// Whether the program's GPU has 64-bit atomics (spec 15.8).
pub fn atomics64() -> bool {
    program().contains(LISTED[1].1)
}

/// 1 or 0 for each of `LISTED`, from a device's `features`.
fn flags(features: wgpu::Features) -> Vec<i64> {
    (LISTED.iter())
        .map(|(_, f)| i64::from(features.contains(*f)))
        .collect()
}

/// What kernel `wgsl` needs of its GPU, from its header: a line `//
/// needs subgroups` or `// needs atomics64` for each (`compiler/backend/wgsl`).
pub(crate) fn needs(wgsl: &str) -> wgpu::Features {
    let header = wgsl.lines().take_while(|l| l.starts_with("//"));
    let named = header.filter_map(|l| l.strip_prefix("// needs "));
    named
        .filter_map(|n| LISTED.iter().find(|(name, _)| *name == n))
        .fold(wgpu::Features::empty(), |all, (_, f)| all | *f)
}

/// Whether kernel `wgsl` may run on `gpu`: it has what the kernel needs,
/// and so does the program's GPU, without which the kernel's calls that
/// need it panic on the CPU (spec 15.8).
pub(crate) fn may_run(gpu: &Gpu, wgsl: &str) -> bool {
    let needs = needs(wgsl);
    gpu.device.features().contains(needs) && program().contains(needs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_gpu_s_limits_come_in_gpu_limits_order() {
        // Fake GPUs: the least a downlevel GPU has, and WebGPU's own.
        let low = wgpu::Limits::downlevel_defaults();
        let want = [1, 1, 2048, 16, 16, 1 << 28, 1 << 27, 16 << 10, 0];
        assert_eq!(numbers(1, true, &low, false), want);
        let web = wgpu::Limits::default();
        let want = [0, 0, 8192, 16, 16, 1 << 28, 1 << 27, 64 << 10, 0];
        assert_eq!(numbers(0, false, &web, false), want);
        // A list holds as many as both limits let it.
        let big = wgpu::Limits {
            max_binding_array_elements_per_shader_stage: 500_000,
            ..Default::default()
        };
        assert_eq!(numbers(0, false, &big, true)[8], 16);
        let bigger = wgpu::Limits {
            max_sampled_textures_per_shader_stage: 1_000_000,
            ..big
        };
        assert_eq!(numbers(0, false, &bigger, true)[8], 500_000);
    }

    /// Listing that took too long leaves no table (spec 15.6), while the
    /// GPU drawing opened ahead of it goes on.
    #[test]
    fn a_gpu_has_its_limits_with_no_table() {
        let Some(g) = devices::compute_gpu() else {
            eprintln!("no GPU: skipped");
            return;
        };
        let listed = limits_of(g, table());
        let alone = limits_of(g, &[]);
        assert_eq!((alone[0], alone[1]), (g.index as i64, 0));
        assert_eq!(alone[2..], listed[2..]);
    }

    #[test]
    fn features_come_in_gpu_features_order_and_kernels_say_what_they_need() {
        assert_eq!(flags(wgpu::Features::empty()), [0, 0]);
        assert_eq!(
            flags(wgpu::Features::SUBGROUP | wgpu::Features::SHADER_F16),
            [1, 0]
        );
        // 64-bit atomics count only with all four of them.
        let min_max = wgpu::Features::SHADER_INT64 | wgpu::Features::SHADER_INT64_ATOMIC_MIN_MAX;
        assert_eq!(flags(has(min_max)), [0, 0]);
        assert_eq!(flags(has(OPTIONAL)), [1, 1]);
        let both = "// work 1\n// needs subgroups\n// needs atomics64\n";
        assert_eq!(needs(both), OPTIONAL);
        let kernel = "// work 2\n// kernel w1\n// needs subgroups\nfn main() {}\n";
        assert_eq!(needs(kernel), wgpu::Features::SUBGROUP);
        // Only the header says it.
        let after = "// work 2\nfn main() {}\n// needs subgroups\n";
        assert_eq!(needs(after), wgpu::Features::empty());
    }
}
