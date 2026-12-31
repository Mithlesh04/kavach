// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values shared by every way of running Kavach, so the interpreter and
//! native code behave exactly alike: exact decimals (spec 2.1), how
//! values print (spec 1.11), JSON text (spec 2.12), where work runs (spec
//! 4.9) and the bookkeeping of agents' guards (spec 8.3).

pub mod agents;
pub mod app;
pub mod base64;
mod big_decimal;
pub mod chrome_trace;
pub mod clipboard;
pub mod compress;
mod contract_text;
pub mod copy_all;
mod decimal;
mod decimal_places;
pub mod driver_threads;
pub mod dry_disk;
pub mod env_file;
pub mod fake_clock;
pub mod fake_fs;
pub mod fake_net;
pub mod fake_window;
pub mod file_info;
pub mod files;
pub mod fine_clock;
pub mod fs_error;
pub mod fs_scope;
pub mod gpu_setting;
pub mod inbox;
pub mod input;
pub mod journal;
pub mod json;
pub mod log;
pub mod math;
mod messages;
pub mod normalize;
pub mod number_text;
mod numbers;
mod place;
mod print;
pub mod processes;
pub mod profiler;
pub mod reads;
pub mod refusals;
pub mod regex;
mod secret_text;
pub mod seeded;
pub mod serial;
pub mod slices;
pub mod stop_holds;
pub mod tasks;
pub mod text_methods;
pub mod trace;
pub mod walks;
pub mod wide;
pub mod writers;
pub mod zones;

pub use big_decimal::{AnyDecimal, BigDecimal};
pub use contract_text::contract_value;
pub use decimal::Decimal;
pub use gpu_setting::{file_gpu, gpu_mode, set_file_gpu, set_file_gpu_cpu};
pub use messages::{
    GPU_RUN_COUNT, GPU_RUN_GROUPS, LEAK_HINT, MAX_CAPACITY, ONE_SENDER_PLACES, RANGE_LIST_HELP,
    bytes_index_panic, bytes_write_panic, capacity_panic, full_panic, gpu_feature_panic,
    leak_message, list_index_panic, no_room, one_sender_panic, size_error, taken_out,
    text_too_long,
};
/// Whole numbers of any size (spec 2.1, decision 0041).
pub use num_bigint::BigInt;
pub use numbers::{big_pow, float_near, float32_near, int_pow, push_svarint, push_varint};
pub use place::{
    GpuPlace, PROGRAM_ROUNDS, RoundCount, cap_note, cores, cores_asked, gpu_place,
    place_count_panic, program_cores, set_file_cores, set_place_hook,
};
pub use print::{format_float, format_float32, push_float, quoted};
pub use secret_text::hide_values;
pub use text_methods::{MAX_REPEAT, repeat};
