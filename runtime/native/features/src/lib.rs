// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The features of native Kavach programs built on other libraries: the
//! network and its encryption, the GPU, windows, sound, Tracy and more.
//!
//! They are a crate of their own so that `runtime/native`, which every
//! program links, can't refer to them. Rust puts the generic code several
//! modules share in any compiled unit of their crate. In one crate, a
//! unit every program needs could name the network, and each program then
//! loaded all these libraries (decision 0024). Code that isn't Rust's
//! (`ring`'s assembly, Tracy's client) can't all be dropped after that.
//!
//! Each feature has a runtime entry of its own (`RtOp::entry`). What the
//! core needs to know of a feature (GPU sums to let go of after a panic,
//! an agent's collector), the feature hands it when first used. `kavach
//! build` links this crate's static library, which holds the core too.
//!
//! `unsafe` is denied here but for the uses decision 0294 lists, each
//! with an `allow` of its own.

// The core's modules, named as if they were this crate's own.
use kavach_runtime_native_core::{
    capacity, crash_stack, display, flat, heap, lists, mapped_lists, opaque, rc, reads, rt,
    rt_agents, rt_big_decimal, rt_bytes, rt_data, rt_end, rt_errors, rt_fake_clock, rt_fake_fs,
    rt_files, rt_inside, rt_json, rt_json_decode, rt_json_wholes, rt_maps, rt_scopes, rt_slices,
    rt_std, rt_task_errors, rt_tasks, rt_text, rt_waits, shapes, text_items,
};

mod rt_agent_start;
mod rt_ai;
mod rt_ai_count;
mod rt_app;
mod rt_audio;
mod rt_clipboard;
mod rt_crypto;
mod rt_draw;
mod rt_fake_net;
mod rt_fake_window;
mod rt_font;
mod rt_gpu;
mod rt_image;
mod rt_input;
mod rt_machine;
mod rt_matrix;
mod rt_net;
mod rt_net_batch;
mod rt_otlp;
mod rt_random;
mod rt_room;
mod rt_run;
mod rt_tracy;
mod rt_video;
mod rt_watch;
mod rt_window;

pub use rt_agent_start::kv_rt_agent_start;
pub use rt_ai::kv_rt_ai;
pub use rt_app::{kv_rt_app, kv_rt_dialog};
pub use rt_audio::kv_rt_audio;
pub use rt_clipboard::kv_rt_clipboard;
pub use rt_crypto::kv_rt_crypto;
pub use rt_draw::kv_rt_draw;
pub use rt_font::kv_rt_font;
pub use rt_gpu::kv_rt_gpu;
pub use rt_image::kv_rt_image;
pub use rt_input::kv_rt_input;
pub use rt_machine::kv_rt_machine;
pub use rt_matrix::kv_rt_matrix;
pub use rt_net::kv_rt_net;
pub use rt_otlp::kv_rt_otlp;
pub use rt_random::kv_rt_random;
pub use rt_room::kv_rt_room;
pub use rt_run::kv_rt_run;
pub use rt_tracy::kv_tracy_start;
pub use rt_video::kv_rt_video;
pub use rt_watch::kv_rt_watch;
pub use rt_window::kv_rt_window;
