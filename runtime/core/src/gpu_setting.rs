// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What `KAVACH_GPU` and `[run] gpu` ask for (spec 15.2, 15.6): the
//! system's choice, the CPU, a device's number, the best device of a
//! vendor, a software GPU, or the low-power one (14.24.3). Read here
//! once, for the compiler's check of `kavach.toml` and for the runtime
//! alike. Also what the program's start set from `[run] gpu`, and where
//! a GPU `map` runs (`gpu_mode`).

/// What a GPU setting asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuSetting {
    /// The system chooses (`auto`; `on` and `check` too, which say only
    /// whether to use a GPU).
    System,
    /// Every GPU `map` on the CPU.
    Cpu,
    /// The device of this number, as `system.gpus()` lists them.
    Number(usize),
    /// The best device of this vendor, named as `system.gpus()` names it.
    Vendor(&'static str),
    /// The first software GPU, which draws on the processor (14.24.3).
    Software,
    /// The best integrated GPU, or the system's choice with none.
    LowPower,
}

/// The vendors a setting may name, as `system.gpus()` writes them.
pub const VENDORS: [&str; 7] = [
    "NVIDIA",
    "AMD",
    "Intel",
    "Apple",
    "Qualcomm",
    "ARM",
    "Microsoft",
];

/// What `text` asks for, in any case; `None` when it reads as nothing.
pub fn read(text: &str) -> Option<GpuSetting> {
    let text = text.trim();
    match text.to_ascii_lowercase().as_str() {
        "" | "auto" | "on" | "check" => Some(GpuSetting::System),
        "cpu" | "off" => Some(GpuSetting::Cpu),
        "software" => Some(GpuSetting::Software),
        "low-power" => Some(GpuSetting::LowPower),
        _ => match text.parse::<usize>() {
            Ok(n) => Some(GpuSetting::Number(n)),
            Err(_) => (VENDORS.iter())
                .find(|v| v.eq_ignore_ascii_case(text))
                .map(|v| GpuSetting::Vendor(v)),
        },
    }
}

/// What a setting that can't be read is told (`said`, the setting as it
/// was written): the values it takes.
pub fn takes(said: &str) -> String {
    format!(
        "{said}: write cpu, auto, software, low-power, a device's number from 0, or a vendor: {} (spec 15.6)",
        VENDORS.join(", ").to_lowercase()
    )
}

/// `[run] gpu = "cpu"` in `kavach.toml` (spec 15.2), set at the start.
static FILE_GPU_CPU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `[run] gpu` naming a device (spec 15.6): a vendor or a number.
static FILE_GPU: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Sets `[run] gpu = "cpu"`; `KAVACH_GPU` at launch still wins.
pub fn set_file_gpu_cpu() {
    FILE_GPU_CPU.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Sets `[run] gpu`: `"cpu"`, or a device's vendor or number (15.6).
pub fn set_file_gpu(text: &str) {
    match read(text) {
        Some(GpuSetting::Cpu) => set_file_gpu_cpu(),
        Some(GpuSetting::System) => {}
        _ => {
            let _ = FILE_GPU.set(text.to_string());
        }
    }
}

/// The device `[run] gpu` names, if it names one.
pub fn file_gpu() -> Option<&'static str> {
    FILE_GPU.get().map(String::as_str)
}

/// Where a `map` with a `gpu fn` runs (spec 15.2): `KAVACH_GPU` (`cpu`
/// is `off`), else `off` with `[run] gpu = "cpu"`, else `""`, the usual.
pub fn gpu_mode() -> String {
    // `on cpu x` (spec 4.9) keeps `x`'s maps on the CPU.
    if crate::place::place().1 == crate::GpuPlace::Cpu {
        return "off".into();
    }
    let file_cpu = FILE_GPU_CPU.load(std::sync::atomic::Ordering::Relaxed);
    mode_of(std::env::var("KAVACH_GPU").ok().as_deref(), file_cpu)
}

/// `gpu_mode` from `KAVACH_GPU` (`env`, read in any case, as
/// `gpu_setting` reads it) and whether `[run] gpu` says the CPU.
fn mode_of(env: Option<&str>, file_cpu: bool) -> String {
    match env.map(|m| m.trim().to_ascii_lowercase()) {
        Some(m) if m == "cpu" => "off".into(),
        Some(m) => m,
        None if file_cpu => "off".into(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_setting_reads_as_what_it_asks_for() {
        let table = [
            ("", Some(GpuSetting::System)),
            ("auto", Some(GpuSetting::System)),
            ("on", Some(GpuSetting::System)),
            ("CHECK", Some(GpuSetting::System)),
            ("cpu", Some(GpuSetting::Cpu)),
            ("Off", Some(GpuSetting::Cpu)),
            ("0", Some(GpuSetting::Number(0))),
            (" 12 ", Some(GpuSetting::Number(12))),
            ("nvidia", Some(GpuSetting::Vendor("NVIDIA"))),
            ("AMD", Some(GpuSetting::Vendor("AMD"))),
            ("intel", Some(GpuSetting::Vendor("Intel"))),
            ("apple", Some(GpuSetting::Vendor("Apple"))),
            ("qualcomm", Some(GpuSetting::Vendor("Qualcomm"))),
            ("Arm", Some(GpuSetting::Vendor("ARM"))),
            ("microsoft", Some(GpuSetting::Vendor("Microsoft"))),
            ("software", Some(GpuSetting::Software)),
            (" Software ", Some(GpuSetting::Software)),
            ("low-power", Some(GpuSetting::LowPower)),
            ("LOW-POWER", Some(GpuSetting::LowPower)),
            ("lowpower", None),
            ("integrated", None),
            ("-1", None),
            ("radeon", None),
            ("gpu1", None),
        ];
        for (text, want) in table {
            assert_eq!(read(text), want, "{text:?}");
        }
    }

    /// `KAVACH_GPU`'s values are read in any case, as `gpu_setting`
    /// reads them (spec 15.2).
    #[test]
    fn gpu_modes_are_read_in_any_case() {
        let table = [
            (Some("cpu"), "off"),
            (Some("CPU"), "off"),
            (Some("Off"), "off"),
            (Some(" off "), "off"),
            (Some("ON"), "on"),
            (Some("Check"), "check"),
            (Some("auto"), "auto"),
            (Some("AUTO"), "auto"),
            (None, ""),
        ];
        for (env, want) in table {
            assert_eq!(super::mode_of(env, false), want, "{env:?}");
        }
        assert_eq!(super::mode_of(None, true), "off");
        assert_eq!(super::mode_of(Some("on"), true), "on");
    }
}
