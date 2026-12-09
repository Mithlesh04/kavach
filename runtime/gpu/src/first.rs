// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Drawing's head start (spec 14.24.3, 15.6): a program's first screen
//! or canvas opens the best GPU Vulkan lists without waiting for the
//! other interfaces to be listed, which takes about 350 ms on a Windows
//! laptop (`benchmarks/ui`, "The first frame"). When Vulkan lists a
//! discrete GPU, the first it lists is device 0 whatever the others
//! list: the table ranks discrete GPUs first and keeps the listing's
//! order, Vulkan's first. So no device's number changes: the rest is
//! listed when other work or `system.gpus()` first needs the table, which
//! takes this device as its device 0.

use crate::device::{self, Gpu};
use crate::listing::{self, Kind, Listed};
use std::sync::{Mutex, MutexGuard, OnceLock};

/// Device 0 as the head start opened it, with how it is listed; `None`
/// when it didn't.
static FIRST: OnceLock<Option<(Listed, &'static Gpu)>> = OnceLock::new();

/// The head start and the listing of the whole table, one at a time, so
/// the table always sees whether the head start opened device 0.
static ORDER: Mutex<()> = Mutex::new(());

pub(crate) fn one_at_a_time() -> MutexGuard<'static, ()> {
    ORDER.lock().unwrap_or_else(|e| e.into_inner())
}

/// The GPU drawing uses, when it is known before the whole table is:
/// no table yet, no `KAVACH_FAKE_GPUS`, no setting naming a device, and
/// a discrete GPU first in Vulkan's list. `None` sends drawing the
/// usual way (`devices::gpu`); so does a lost device.
pub(crate) fn device() -> Option<&'static Gpu> {
    let _one = one_at_a_time();
    if crate::devices::listed_yet() && FIRST.get().is_none() {
        return None;
    }
    let (_, g) = FIRST.get_or_init(open).as_ref()?;
    (!g.is_lost()).then_some(*g)
}

/// Opens the first GPU Vulkan lists, if it is discrete and nothing asks
/// for another.
fn open() -> Option<(Listed, &'static Gpu)> {
    let set = std::env::var("KAVACH_GPU").ok();
    let named = crate::choice::setting_text(set.as_deref(), kavach_runtime_core::file_gpu());
    if std::env::var_os("KAVACH_FAKE_GPUS").is_some() || named.is_some() {
        return None;
    }
    let (Some(listed), _) = listing::vulkan() else {
        return None;
    };
    let (l, instance, adapter) = listing::ranked(listed.iter().collect(), |r| &r.0)
        .first()
        .copied()?;
    if l.kind != Kind::Discrete {
        return None;
    }
    let g = device::open(0, instance.clone(), adapter.clone()).ok()?;
    if std::env::var_os("KAVACH_PAR_LOG").is_some() {
        eprintln!("kavach: GPU 0 ({}, {}) opened", l.name, l.backend);
    }
    Some((l.clone(), Box::leak(Box::new(g))))
}

/// Device 0 as the head start opened it, for the table, if the table
/// lists it as its device 0 (it always does: see above).
pub(crate) fn opened(first: Option<&Listed>) -> Option<&'static Gpu> {
    let (l, g) = FIRST.get()?.as_ref()?;
    (Some(l) == first).then_some(*g)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu(name: &str, kind: Kind, backend: &str) -> Listed {
        let vendor = 0x10de;
        let (bus, model) = (String::new(), 0);
        let (name, backend) = (name.into(), backend.into());
        Listed {
            name,
            vendor,
            kind,
            backend,
            bus,
            model,
        }
    }

    /// Vulkan's first discrete GPU is device 0 whatever the interfaces
    /// listed after it add: the claim the head start rests on.
    #[test]
    fn vulkans_first_discrete_gpu_stays_device_0() {
        let vulkan = [
            gpu("Intel UHD 770", Kind::Integrated, "vulkan"),
            gpu("RTX 4050", Kind::Discrete, "vulkan"),
            gpu("RTX 4090", Kind::Discrete, "vulkan"),
        ];
        let later = [
            vec![],
            vec![gpu("Radeon RX 7900", Kind::Discrete, "dx12")],
            vec![gpu("RTX 4050", Kind::Discrete, "dx12")],
            vec![
                gpu("Microsoft Basic Render Driver", Kind::Software, "dx12"),
                gpu("Arc A770", Kind::Discrete, "gl"),
            ],
        ];
        let first = listing::ranked(vulkan.to_vec(), |l| l)[0].clone();
        assert_eq!(first.name, "RTX 4050");
        for rest in later {
            let all = vulkan.iter().cloned().chain(rest).collect();
            assert_eq!(listing::ranked(all, |l| l)[0], first);
        }
    }
}
