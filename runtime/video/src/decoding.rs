// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Decoders for `std.video` (spec 14.38, decision 0214), kept by number
//! as encoders are: H.264 or AV1 packets into pictures, through the
//! system's own decoders. Windows has them through Media Foundation
//! (`mf_decoder.rs`), Linux through VA-API (`va_decoder.rs`); other
//! systems have none yet. Each picture waits in
//! its decoder as sRGB pixels until it is taken to make a texture.

use super::{Codec, convert, packets};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

#[cfg(windows)]
use super::mf_decoder as system;
#[cfg(target_os = "linux")]
use super::va_decoder as system;

/// Why decoding failed: spec 14.38's `VideoError` variants.
#[derive(Debug, PartialEq, Eq)]
pub enum Fault {
    /// The system has no decoder for it, or it stopped working.
    Unavailable(String),
    /// The packet can't be decoded.
    Bad(String),
}

impl Fault {
    /// The `VideoError` variant's name and its reason.
    pub fn parts(self) -> (&'static str, String) {
        match self {
            Fault::Unavailable(why) => ("Unavailable", why),
            Fault::Bad(why) => ("BadVideo", why),
        }
    }
}

/// A decoded picture as the system's decoder gave it: NV12 with no
/// padding (`convert::rgba`), its size, and its time.
pub(crate) struct Picture {
    pub nv12: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub time: i64,
}

/// Where no system decoder is built yet: every decoder is refused.
#[cfg(not(any(windows, target_os = "linux")))]
mod system {
    use super::{Codec, Fault, Picture};

    pub(crate) struct Decoder;

    impl Decoder {
        pub(crate) fn open(_: Codec) -> Result<Self, String> {
            Err("video decoding isn't built for this system yet".into())
        }

        pub(crate) fn push(&mut self, _: &[u8], _: i64) -> Result<Vec<Picture>, Fault> {
            Ok(Vec::new())
        }

        pub(crate) fn drain(&mut self) -> Result<Vec<Picture>, Fault> {
            Ok(Vec::new())
        }
    }
}

/// A packet's `at` as a time for the system's decoder, which only
/// carries it to the picture: as if 30 pictures a second, in 100 ns.
const STEP: i64 = 333_333;

/// One decoder and the pictures it gave that wait to be taken.
struct Kept {
    decoder: system::Decoder,
    codec: Codec,
    /// A key packet came since it started or finished.
    keyed: bool,
    ready: VecDeque<(u32, u32, Vec<u8>)>,
}

#[derive(Default)]
struct Store {
    next: i64,
    kept: HashMap<i64, Arc<Mutex<Kept>>>,
}

fn store() -> MutexGuard<'static, Store> {
    static STORE: LazyLock<Mutex<Store>> = LazyLock::new(Mutex::default);
    STORE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Decoder `n`, locked for one call.
fn with<R>(n: i64, f: impl FnOnce(&mut Kept) -> Result<R, Fault>) -> Result<R, Fault> {
    let Some(kept) = store().kept.get(&n).cloned() else {
        return Err(Fault::Unavailable("the decoder is gone".into()));
    };
    let mut k = kept.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut k)
}

/// A decoder of `codec`'s packets (H.264 or AV1): its number, or why
/// there is none.
pub fn decoder(codec: Codec) -> Result<i64, Fault> {
    if codec == Codec::Aac {
        return Err(Fault::Unavailable("no such decoder".into()));
    }
    let decoder = system::Decoder::open(codec).map_err(Fault::Unavailable)?;
    let mut s = store();
    s.next += 1;
    let n = s.next;
    let kept = Kept {
        decoder,
        codec,
        keyed: false,
        ready: VecDeque::new(),
    };
    s.kept.insert(n, Arc::new(Mutex::new(kept)));
    Ok(n)
}

/// Keeps `pictures` as sRGB pixels: the `at`, width and height of each,
/// three numbers a picture.
fn take_in(k: &mut Kept, pictures: Vec<Picture>) -> Vec<i64> {
    let mut info = Vec::with_capacity(pictures.len() * 3);
    for p in pictures {
        let (w, h) = (p.width as u32, p.height as u32);
        k.ready
            .push_back((w, h, convert::rgba(&p.nv12, p.width, p.height)));
        let at = (p.time + STEP / 2).div_euclid(STEP);
        info.extend([at, i64::from(w), i64::from(h)]);
    }
    info
}

/// Hands decoder `n` the packet `data`, picture `at`, a key one if
/// `key`: the `at`, width and height of each picture ready, which
/// `picture` gives in turn. A packet before any key packet gives none.
pub fn decode(n: i64, data: &[u8], at: i64, key: bool) -> Result<Vec<i64>, Fault> {
    with(n, |k| {
        let form = match k.codec {
            Codec::Av1 => packets::av1_form(data),
            _ => packets::h264_form(data),
        };
        if !form {
            return Err(Fault::Bad(
                "these bytes aren't a packet of the codec".into(),
            ));
        }
        if !k.keyed && !key {
            return Ok(Vec::new());
        }
        k.keyed = true;
        let pictures = k.decoder.push(data, at.saturating_mul(STEP))?;
        Ok(take_in(k, pictures))
    })
}

/// The pictures decoder `n` still held, as `decode` gives them; then it
/// takes packets again from a key packet.
pub fn finish_decoding(n: i64) -> Result<Vec<i64>, Fault> {
    with(n, |k| {
        k.keyed = false;
        let pictures = k.decoder.drain()?;
        Ok(take_in(k, pictures))
    })
}

/// Decoder `n`'s next picture waiting to be taken: its width, height
/// and sRGB pixels, four bytes a pixel, row by row from the top.
pub fn picture(n: i64) -> Option<(u32, u32, Vec<u8>)> {
    with(n, |k| Ok(k.ready.pop_front())).ok().flatten()
}

/// Lets decoder `n` go, with the pictures it still held.
pub fn drop_decoder(n: i64) {
    let gone = store().kept.remove(&n);
    drop(gone);
}
