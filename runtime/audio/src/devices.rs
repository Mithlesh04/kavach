// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The sound devices (spec 14.27): every output and input the system
//! has, its default first, by the name `use_output` and `listen` take and
//! how many channels it plays. `KAVACH_FAKE_SOUND_DEVICES` stands in for
//! the list in tests; a fake entry with a real device's name opens that
//! device.

/// A sound output or input: the system's name for it, and its channels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundDevice {
    pub name: String,
    pub channels: u16,
}

/// The outputs, or the inputs, the system's default first; none where
/// the system can't list them.
pub fn list(inputs: bool) -> Vec<SoundDevice> {
    match std::env::var("KAVACH_FAKE_SOUND_DEVICES") {
        Ok(fake) => parse_fake(&fake, inputs),
        Err(_) => system::list(inputs),
    }
}

/// The device `name` names: `None` for `""`, the system's default; or
/// why there is none of that name.
pub(crate) fn find(name: &str, inputs: bool) -> Result<Option<SoundDevice>, String> {
    if name.is_empty() {
        return Ok(None);
    }
    let what = if inputs { "input" } else { "output" };
    (list(inputs).into_iter())
        .find(|d| d.name == name)
        .map(Some)
        .ok_or_else(|| format!("there is no sound {what} named \"{name}\""))
}

/// The entries of `KAVACH_FAKE_SOUND_DEVICES` of one kind, in order:
/// entries split by `;`, each `output:channels:name` or
/// `input:channels:name`, the name last so it may hold `:`. An entry that
/// doesn't read so is left out.
pub(crate) fn parse_fake(text: &str, inputs: bool) -> Vec<SoundDevice> {
    let want = if inputs { "input" } else { "output" };
    (text.split(';'))
        .filter_map(|entry| {
            let mut parts = entry.trim().splitn(3, ':');
            let (kind, channels, name) = (parts.next()?, parts.next()?, parts.next()?);
            let channels = channels
                .parse::<u16>()
                .ok()
                .filter(|c| (1..=64).contains(c))?;
            (kind == want && !name.is_empty()).then(|| SoundDevice {
                name: name.to_string(),
                channels,
            })
        })
        .collect()
}

/// The channels of an ALSA device, by its name: its surround devices'
/// own (`surround51` 6, `surround71` 8, and so on), and 2 for every
/// other, as `default` mixes to what the speakers have (spec 14.27).
#[cfg(any(target_os = "linux", test))]
pub(crate) fn alsa_channels(name: &str) -> u16 {
    match name.split(':').next().unwrap_or("") {
        "surround21" => 3,
        "surround40" => 4,
        "surround41" | "surround50" => 5,
        "surround51" => 6,
        "surround71" => 8,
        _ => 2,
    }
}

/// ALSA's PCM devices, `default` first.
#[cfg(target_os = "linux")]
mod system {
    use super::{SoundDevice, alsa_channels};

    pub(super) fn list(inputs: bool) -> Vec<SoundDevice> {
        let mut names = crate::alsa::names(inputs).unwrap_or_default();
        if let Some(i) = names.iter().position(|n| n == "default") {
            let default = names.remove(i);
            names.insert(0, default);
        }
        (names.into_iter())
            .map(|name| SoundDevice {
                channels: alsa_channels(&name),
                name,
            })
            .collect()
    }
}

/// `cpal`'s devices, the default first; and a device found by name.
#[cfg(not(target_os = "linux"))]
mod system {
    use super::SoundDevice;
    use cpal::traits::{DeviceTrait, HostTrait};

    /// The name the system shows for `device`.
    fn name_of(device: &cpal::Device) -> String {
        device
            .description()
            .map_or_else(|_| device.to_string(), |d| d.name().to_string())
    }

    pub(super) fn list(inputs: bool) -> Vec<SoundDevice> {
        let host = cpal::default_host();
        let default = match inputs {
            true => host.default_input_device(),
            false => host.default_output_device(),
        };
        let default = default.and_then(|d| d.id().ok());
        let Ok(devices) = host.devices() else {
            return Vec::new();
        };
        let mut found: Vec<(bool, SoundDevice)> = (devices.into_iter())
            .filter_map(|d| {
                let config = match inputs {
                    true => d.default_input_config(),
                    false => d.default_output_config(),
                };
                let channels = config.ok()?.channels().max(1);
                let is_default = default.is_some() && d.id().ok() == default;
                Some((
                    !is_default,
                    SoundDevice {
                        name: name_of(&d),
                        channels,
                    },
                ))
            })
            .collect();
        // The default first; the rest in the system's order.
        found.sort_by_key(|(rest, _)| *rest);
        found.into_iter().map(|(_, d)| d).collect()
    }

    /// The output (or input) named `name`, or the system's default for
    /// `None`; or why there is none.
    pub(crate) fn device(name: Option<&str>, inputs: bool) -> Result<cpal::Device, String> {
        let host = cpal::default_host();
        let what = if inputs { "microphone" } else { "sound output" };
        let Some(name) = name else {
            let default = match inputs {
                true => host.default_input_device(),
                false => host.default_output_device(),
            };
            return default.ok_or_else(|| format!("this machine has no {what}"));
        };
        let devices = host.devices().map_err(|e| e.to_string())?;
        let mut devices = devices.into_iter();
        devices
            .find(|d| name_of(d) == name)
            .ok_or_else(|| format!("the {what} \"{name}\" can't be opened"))
    }
}

#[cfg(not(target_os = "linux"))]
pub(crate) use system::device;
