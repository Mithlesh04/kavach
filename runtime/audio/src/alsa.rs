// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! ALSA on Linux, loaded the first time a program plays or records sound
//! (decision 0151), so `kavach` and native programs start on machines
//! without `libasound.so.2`. A machine without it gets an error from the
//! call that needed sound, which becomes `AudioError.Unavailable`.
//!
//! `Pcm` opens a device by name (`default`, the system's own),
//! interleaved, with 32-bit floats or else 16-bit integers, and writes
//! or reads whole periods; an underrun or overrun is recovered from.
//! `names` lists the devices (spec 14.27). The calls into the loaded
//! library, and `free` for the names it gives, are the only `unsafe`
//! code in this crate.

#![allow(unsafe_code)]

use libloading::Library;
use std::ffi::{CStr, CString, c_char, c_int, c_long, c_uint, c_ulong, c_void};
use std::ptr::null_mut;
use std::sync::OnceLock;

/// The file every Linux system with ALSA has.
const LIBRARY: &str = "libasound.so.2";

// `snd_pcm_stream_t`, `snd_pcm_access_t` and `snd_pcm_format_t` values,
// from `pcm.h`; formats in the machine's own byte order.
const STREAM_PLAYBACK: c_int = 0;
const STREAM_CAPTURE: c_int = 1;
const ACCESS_RW_INTERLEAVED: c_int = 3;
const FORMAT_S16: c_int = if cfg!(target_endian = "little") { 2 } else { 3 };
const FORMAT_FLOAT: c_int = if cfg!(target_endian = "little") {
    14
} else {
    15
};

type Handle = *mut c_void;
type Params = *mut c_void;

/// The functions taken from the library, which stays loaded for good.
struct Api {
    _library: Library,
    open: unsafe extern "C" fn(*mut Handle, *const c_char, c_int, c_int) -> c_int,
    close: unsafe extern "C" fn(Handle) -> c_int,
    params_malloc: unsafe extern "C" fn(*mut Params) -> c_int,
    params_free: unsafe extern "C" fn(Params),
    params_any: unsafe extern "C" fn(Handle, Params) -> c_int,
    set_access: unsafe extern "C" fn(Handle, Params, c_int) -> c_int,
    test_format: unsafe extern "C" fn(Handle, Params, c_int) -> c_int,
    set_format: unsafe extern "C" fn(Handle, Params, c_int) -> c_int,
    set_channels_near: unsafe extern "C" fn(Handle, Params, *mut c_uint) -> c_int,
    set_rate_near: unsafe extern "C" fn(Handle, Params, *mut c_uint, *mut c_int) -> c_int,
    set_period_near: unsafe extern "C" fn(Handle, Params, *mut c_ulong, *mut c_int) -> c_int,
    set_buffer_near: unsafe extern "C" fn(Handle, Params, *mut c_ulong) -> c_int,
    install: unsafe extern "C" fn(Handle, Params) -> c_int,
    get_period: unsafe extern "C" fn(Params, *mut c_ulong, *mut c_int) -> c_int,
    writei: unsafe extern "C" fn(Handle, *const c_void, c_ulong) -> c_long,
    readi: unsafe extern "C" fn(Handle, *mut c_void, c_ulong) -> c_long,
    recover: unsafe extern "C" fn(Handle, c_int, c_int) -> c_int,
    strerror: unsafe extern "C" fn(c_int) -> *const c_char,
    name_hint: unsafe extern "C" fn(c_int, *const c_char, *mut *mut *mut c_void) -> c_int,
    get_hint: unsafe extern "C" fn(*const c_void, *const c_char) -> *mut c_char,
    free_hint: unsafe extern "C" fn(*mut *mut c_void) -> c_int,
}

unsafe extern "C" {
    /// The C library's `free`, for the text ALSA's hints give, which it
    /// made with `malloc`.
    fn free(ptr: *mut c_void);
}

/// The library, loaded once; or why it can't be.
fn api() -> Result<&'static Api, String> {
    static API: OnceLock<Result<Api, String>> = OnceLock::new();
    API.get_or_init(load).as_ref().map_err(Clone::clone)
}

fn load() -> Result<Api, String> {
    // SAFETY: libasound's initialisers only set up its own state, and it
    // is loaded once, here, and never unloaded (`Api` lives in a static).
    let library = unsafe { Library::new(LIBRARY) }.map_err(unloaded)?;
    let l = &library;
    // SAFETY: each field's type is that function's C signature in ALSA's
    // `pcm.h` and `control.h` (its enums are `int`, frame counts `unsigned
    // long` and `long`), and the pointers are used only while `library`, kept in
    // `Api`, stays loaded.
    unsafe {
        Ok(Api {
            open: symbol(l, c"snd_pcm_open")?,
            close: symbol(l, c"snd_pcm_close")?,
            params_malloc: symbol(l, c"snd_pcm_hw_params_malloc")?,
            params_free: symbol(l, c"snd_pcm_hw_params_free")?,
            params_any: symbol(l, c"snd_pcm_hw_params_any")?,
            set_access: symbol(l, c"snd_pcm_hw_params_set_access")?,
            test_format: symbol(l, c"snd_pcm_hw_params_test_format")?,
            set_format: symbol(l, c"snd_pcm_hw_params_set_format")?,
            set_channels_near: symbol(l, c"snd_pcm_hw_params_set_channels_near")?,
            set_rate_near: symbol(l, c"snd_pcm_hw_params_set_rate_near")?,
            set_period_near: symbol(l, c"snd_pcm_hw_params_set_period_size_near")?,
            set_buffer_near: symbol(l, c"snd_pcm_hw_params_set_buffer_size_near")?,
            install: symbol(l, c"snd_pcm_hw_params")?,
            get_period: symbol(l, c"snd_pcm_hw_params_get_period_size")?,
            writei: symbol(l, c"snd_pcm_writei")?,
            readi: symbol(l, c"snd_pcm_readi")?,
            recover: symbol(l, c"snd_pcm_recover")?,
            strerror: symbol(l, c"snd_strerror")?,
            name_hint: symbol(l, c"snd_device_name_hint")?,
            get_hint: symbol(l, c"snd_device_name_get_hint")?,
            free_hint: symbol(l, c"snd_device_name_free_hint")?,
            _library: library,
        })
    }
}

/// Function `name` of `library`, as a pointer of type `T`.
///
/// # Safety
///
/// `T` must be the function's own signature, and the pointer must not be
/// called once `library` is unloaded.
unsafe fn symbol<T: Copy>(library: &Library, name: &CStr) -> Result<T, String> {
    // SAFETY: passed on to the caller, as above.
    unsafe { library.get::<T>(name.to_bytes_with_nul()) }
        .map(|f| *f)
        .map_err(unloaded)
}

fn unloaded(e: libloading::Error) -> String {
    format!("ALSA's sound library can't be loaded ({e})")
}

impl Api {
    /// ALSA's words for error `code`.
    fn error(&self, code: c_int) -> String {
        // SAFETY: `snd_strerror` takes any number and gives a pointer to
        // a static, NUL-ended string (or null, checked).
        let text = unsafe { (self.strerror)(code) };
        if text.is_null() {
            return format!("error {code}");
        }
        // SAFETY: not null, and static and NUL-ended, as above.
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    }

    /// `Err` with ALSA's words when `code`, a result, is below zero.
    fn check(&self, code: c_int, doing: &str) -> Result<(), String> {
        if code < 0 {
            Err(format!("{doing}: {}", self.error(code)))
        } else {
            Ok(())
        }
    }
}

/// The samples a `Pcm` takes or gives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Format {
    F32,
    I16,
}

/// A sample type a `Pcm` reads or writes: its format and conversions.
pub(crate) trait Sample: Copy + Default {
    const FORMAT: Format;
    fn from_f32(s: f32) -> Self;
    fn to_f32(self) -> f32;
}

impl Sample for f32 {
    const FORMAT: Format = Format::F32;
    fn from_f32(s: f32) -> Self {
        s
    }
    fn to_f32(self) -> f32 {
        self
    }
}

impl Sample for i16 {
    const FORMAT: Format = Format::I16;
    fn from_f32(s: f32) -> Self {
        // `as` saturates; NaN becomes 0.
        (s.clamp(-1.0, 1.0) * 32_767.0) as i16
    }
    fn to_f32(self) -> f32 {
        f32::from(self) / 32_768.0
    }
}

/// A PCM device, open for output or input: used by the one thread that
/// opened it, and closed when dropped.
pub(crate) struct Pcm {
    api: &'static Api,
    handle: Handle,
    pub(crate) format: Format,
    pub(crate) rate: u32,
    pub(crate) channels: usize,
    /// Frames in a period, the piece the device takes or gives at a time.
    pub(crate) period: usize,
}

impl Pcm {
    /// Opens device `name` (`default` for the system's), for input or
    /// output, at about `rate` frames a second and `channels` channels;
    /// or why it can't.
    pub(crate) fn open(input: bool, name: &str, rate: u32, channels: u32) -> Result<Pcm, String> {
        let api = api()?;
        let (stream, what) = match input {
            true => (STREAM_CAPTURE, "the microphone"),
            false => (STREAM_PLAYBACK, "the sound output"),
        };
        let c_name = CString::new(name).map_err(|_| format!("{what} {name:?} can't be opened"))?;
        let mut handle = null_mut();
        // SAFETY: `handle` is a place for the new handle; the name is a
        // NUL-ended string; mode 0 is blocking.
        let code = unsafe { (api.open)(&mut handle, c_name.as_ptr(), stream, 0) };
        api.check(code, &format!("{what} can't be opened"))?;
        // From here on, `Drop` closes it.
        let mut pcm = Pcm {
            api,
            handle,
            format: Format::F32,
            rate: 0,
            channels: 0,
            period: 0,
        };
        pcm.configure(rate, channels)
            .map_err(|why| format!("{what} can't be set up: {why}"))?;
        Ok(pcm)
    }

    /// Sets the device's format, channels, rate and sizes: a period of
    /// about 10 ms, and a buffer of four.
    fn configure(&mut self, rate: u32, channels: u32) -> Result<(), String> {
        let (api, h) = (self.api, self.handle);
        let mut params = null_mut();
        // SAFETY: `params` is a place for the new parameters.
        api.check(unsafe { (api.params_malloc)(&mut params) }, "no memory")?;
        let params = ParamsGuard(api, params);
        let p = params.1;
        let mut rate = rate as c_uint;
        let mut channels = channels as c_uint;
        let mut dir: c_int = 0;
        let mut period = c_ulong::from(rate / 100).max(64);
        let mut buffer = period * 4;
        // SAFETY: `h` is the open handle and `p` the parameters made
        // above; every pointer passed is to a local that outlives the call.
        unsafe {
            api.check((api.params_any)(h, p), "its settings can't be read")?;
            let access = (api.set_access)(h, p, ACCESS_RW_INTERLEAVED);
            api.check(access, "it doesn't take interleaved samples")?;
            self.format = if (api.test_format)(h, p, FORMAT_FLOAT) == 0 {
                Format::F32
            } else {
                Format::I16
            };
            let format = match self.format {
                Format::F32 => FORMAT_FLOAT,
                Format::I16 => FORMAT_S16,
            };
            let set = (api.set_format)(h, p, format);
            api.check(set, "it takes neither 32-bit floats nor 16-bit integers")?;
            let set = (api.set_channels_near)(h, p, &mut channels);
            api.check(set, "its channels can't be set")?;
            api.check(
                (api.set_rate_near)(h, p, &mut rate, &mut dir),
                "its rate can't be set",
            )?;
            // The sizes are wishes: a device keeps its own if it must.
            let _ = (api.set_period_near)(h, p, &mut period, &mut dir);
            let _ = (api.set_buffer_near)(h, p, &mut buffer);
            api.check((api.install)(h, p), "its settings aren't taken")?;
            api.check((api.get_period)(p, &mut period, &mut dir), "no period")?;
        }
        self.rate = rate as u32;
        self.channels = (channels as usize).max(1);
        self.period = (period as usize).max(1);
        Ok(())
    }

    /// Plays `samples`, whole frames, waiting while the device's buffer
    /// is full; after an underrun it starts again.
    pub(crate) fn write<T: Sample>(&self, samples: &[T]) -> Result<(), String> {
        if T::FORMAT != self.format {
            return Err("the samples aren't the device's format".into());
        }
        let frames = samples.len() / self.channels;
        let mut done = 0;
        while done < frames {
            let rest = &samples[done * self.channels..frames * self.channels];
            // SAFETY: `rest` holds `frames - done` whole frames of the
            // device's format (checked above), interleaved, and the call
            // reads no more; the handle is open.
            let n = unsafe {
                (self.api.writei)(
                    self.handle,
                    rest.as_ptr().cast(),
                    (frames - done) as c_ulong,
                )
            };
            if n < 0 {
                self.recover(n)?;
            } else {
                done += n as usize;
            }
        }
        Ok(())
    }

    /// Records into `samples`, whole frames, waiting for the device: how
    /// many frames came. After an overrun it starts again, with none.
    pub(crate) fn read<T: Sample>(&self, samples: &mut [T]) -> Result<usize, String> {
        if T::FORMAT != self.format {
            return Err("the samples aren't the device's format".into());
        }
        let frames = samples.len() / self.channels;
        // SAFETY: `samples` has room for `frames` whole frames of the
        // device's format (checked above), and the call writes no more;
        // the handle is open.
        let n = unsafe {
            (self.api.readi)(self.handle, samples.as_mut_ptr().cast(), frames as c_ulong)
        };
        if n < 0 {
            self.recover(n)?;
            return Ok(0);
        }
        Ok(n as usize)
    }

    /// Starts the device again after error `n` (an underrun, an overrun,
    /// a suspend, a signal), or says why it can't.
    fn recover(&self, n: c_long) -> Result<(), String> {
        let code = c_int::try_from(n).unwrap_or(c_int::MIN);
        // SAFETY: the handle is open; `1` asks for no message.
        let r = unsafe { (self.api.recover)(self.handle, code, 1) };
        self.api.check(r, "the sound device stopped")
    }
}

impl Drop for Pcm {
    fn drop(&mut self) {
        // SAFETY: the handle is open, and closed only here, once.
        unsafe { (self.api.close)(self.handle) };
    }
}

/// The names of the PCM devices ALSA knows for input or output, in its
/// order (spec 14.27).
pub(crate) fn names(input: bool) -> Result<Vec<String>, String> {
    let api = api()?;
    let mut hints: *mut *mut c_void = null_mut();
    // SAFETY: card -1 asks for every card; the kind is a NUL-ended
    // string; `hints` is a place for the list.
    let code = unsafe { (api.name_hint)(-1, c"pcm".as_ptr(), &mut hints) };
    api.check(code, "the sound devices can't be listed")?;
    let mut names = Vec::new();
    let mut at = hints;
    loop {
        // SAFETY: the list ends with a null pointer, and `at` never
        // passes it.
        let hint = unsafe { *at };
        if hint.is_null() {
            break;
        }
        // No "IOID" means both ways.
        let wanted = match hint_text(api, hint, c"IOID").as_deref() {
            None => true,
            Some("Input") => input,
            Some("Output") => !input,
            Some(_) => false,
        };
        if wanted && let Some(name) = hint_text(api, hint, c"NAME") {
            names.push(name);
        }
        // SAFETY: `hint` wasn't the null at the end, so the next entry is
        // still in the list.
        at = unsafe { at.add(1) };
    }
    // SAFETY: the list `snd_device_name_hint` made, freed once, here.
    unsafe { (api.free_hint)(hints) };
    Ok(names)
}

/// Field `id` of `hint`, one of a hint list's entries, as text.
fn hint_text(api: &Api, hint: *mut c_void, id: &CStr) -> Option<String> {
    // SAFETY: `hint` is an entry of a list not yet freed, and `id` a
    // NUL-ended string.
    let text = unsafe { (api.get_hint)(hint, id.as_ptr()) };
    if text.is_null() {
        return None;
    }
    // SAFETY: not null: a NUL-ended string ALSA made for us.
    let out = unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned();
    // SAFETY: made with `malloc` by ALSA for the caller to free; freed
    // once, here, and not used after.
    unsafe { free(text.cast()) };
    Some(out)
}

/// Hardware parameters, freed when dropped.
struct ParamsGuard(&'static Api, Params);

impl Drop for ParamsGuard {
    fn drop(&mut self) {
        // SAFETY: made by `snd_pcm_hw_params_malloc`, freed only here.
        unsafe { (self.0.params_free)(self.1) };
    }
}

#[cfg(test)]
mod tests {
    use super::Sample;

    #[test]
    fn samples_convert_and_clamp() {
        assert_eq!(i16::from_f32(1.0), 32_767);
        assert_eq!(i16::from_f32(-2.0), -32_767);
        assert_eq!(i16::from_f32(f32::NAN), 0);
        assert_eq!(i16::from_f32(0.5), 16_383);
        assert_eq!((-32_768i16).to_f32(), -1.0);
        assert_eq!(f32::from_f32(1.5), 1.5);
    }

    #[test]
    fn without_alsa_the_reason_names_the_library() {
        // Only on a machine without ALSA; with it, nothing is checked.
        if let Err(why) = super::api() {
            assert!(why.contains("libasound.so.2"), "{why}");
        }
    }
}
