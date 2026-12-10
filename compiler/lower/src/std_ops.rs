// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which op carries out each standard library function that maps to one
//! op, its arguments as they are (spec 14). Functions that need more work
//! (`json`, `time.sleep`, `crypto`, TLS) are lowered in `lower_std.rs`.

use kavach_kir::RtOp;

/// The op for `module.name`, if it is one of these or the catalog
/// (decision 0168) gives it one.
pub(crate) fn std_op(module: &str, name: &str) -> Option<RtOp> {
    if let Some(op) = kavach_kir::catalog::op(module, name) {
        return Some(op);
    }
    Some(match (module, name) {
        ("input", "start_id") => RtOp::InputStart,
        ("input", "pads_id") => RtOp::InputPads,
        ("input", "names_id") => RtOp::InputNames,
        ("input", "rumble_id") => RtOp::InputRumble,
        ("process", "start_id") => RtOp::RunStart,
        ("process", "next_id") => RtOp::RunNext,
        ("process", "exit_id") => RtOp::RunExit,
        ("process", "kill_id") => RtOp::RunKill,
        ("process", "close_id") => RtOp::RunClose,
        ("process", "peak_bytes_id") => RtOp::RunPeak,
        ("process", "cpu_ms_id") => RtOp::RunCpu,
        ("process", "plugin_open_id") => RtOp::RunPluginOpen,
        ("process", "plugin_send_id") => RtOp::RunPluginSend,
        ("process", "plugin_next_id") => RtOp::RunPluginNext,
        ("process", "plugin_why_id") => RtOp::RunPluginWhy,
        ("process", "plugin_close_id") => RtOp::RunPluginClose,
        ("system", "basic_text_id" | "text_id") => RtOp::MachineText,
        ("system", "basic_number_id" | "number_id") => RtOp::MachineNumber,
        ("system", "gpus_id") => RtOp::MachineGpus,
        ("system", "rows_id") => RtOp::MachineRows,
        ("system", "critical_id") => RtOp::MachineCritical,
        ("system", "act_id") => RtOp::MachineAct,
        ("system", "events_open_id") => RtOp::MachineEventsOpen,
        ("system", "events_next_id") => RtOp::MachineEventsNext,
        ("system", "events_close_id") => RtOp::MachineEventsClose,
        ("matrix", "product_id") => RtOp::MatrixProduct,
        ("matrix", "view_id") => RtOp::BytesView,
        ("matrix", "gpu_id") => RtOp::GpuTensor,
        ("matrix", "where_id") => RtOp::GpuTensorWhere,
        ("matrix", "checked_id") => RtOp::GpuCheck,
        ("log", "metric_id") => RtOp::OtlpMetric,
        ("log", "trace_id_text") => RtOp::ScopeTraceId,
        ("log", "traceparent_text") => RtOp::ScopeTraceparent,
        ("log", "name_span_id") => RtOp::ScopeRename,
        ("app", "dir_id") => RtOp::AppDir,
        ("app", "crash_id") => RtOp::AppCrashReports,
        ("app", "dialog_id") => RtOp::AppDialog,
        ("font", "metrics_id") => RtOp::FontMetrics,
        ("font", "shape_id") => RtOp::FontShape,
        ("font", "atlas_id") => RtOp::FontAtlas,
        ("font", "atlas_boxes_id") => RtOp::FontAtlasBoxes,
        ("font", "atlas_pixels_id") => RtOp::FontAtlasPixels,
        ("font", "atlas_base_id") => RtOp::FontAtlasBase,
        ("font", "installed_id") => RtOp::FontInstalled,
        ("font", "fallback_id") => RtOp::FontFallback,
        ("font", "file_id") => RtOp::FontFile,
        ("clipboard", "read_text") => RtOp::ClipReadText,
        ("clipboard", "write_text") => RtOp::ClipWriteText,
        ("clipboard", "read_image_id") => RtOp::ClipReadImage,
        ("clipboard", "write_image_id") => RtOp::ClipWriteImage,
        ("clipboard", "read_html_id") => RtOp::ClipReadHtml,
        ("clipboard", "write_html") => RtOp::ClipWriteHtml,
        ("clipboard", "read_files_id") => RtOp::ClipReadFiles,
        _ => return None,
    })
}
