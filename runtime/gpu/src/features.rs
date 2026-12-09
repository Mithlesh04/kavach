// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the program's GPU that draws can do (spec 14.24.5): its limits,
//! and which GPU it is, so a program sees when drawing fell back to a
//! software GPU (14.24.3).

use crate::devices::{gpu, table};
use crate::listing::Kind;

/// The GPU that draws: its number, 1 when it is software, then its
/// limits in `GpuLimits`' order; or why there is none.
pub fn limits() -> Result<Vec<i64>, String> {
    let g = gpu().ok_or(crate::draw::NO_GPU)?;
    let software = table()[g.index].listed.kind == Kind::Software;
    Ok(numbers(g.index, software, &g.device.limits()))
}

/// Device `index`'s numbers for `GpuLimits`, from its `limits`.
fn numbers(index: usize, software: bool, limits: &wgpu::Limits) -> Vec<i64> {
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
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_gpu_s_limits_come_in_gpu_limits_order() {
        // Fake GPUs: the least a downlevel GPU has, and WebGPU's own.
        let low = wgpu::Limits::downlevel_defaults();
        let want = [1, 1, 2048, 16, 16, 1 << 28, 1 << 27, 16 << 10];
        assert_eq!(numbers(1, true, &low), want);
        let web = wgpu::Limits::default();
        let want = [0, 0, 8192, 16, 16, 1 << 28, 1 << 27, 64 << 10];
        assert_eq!(numbers(0, false, &web), want);
    }
}
