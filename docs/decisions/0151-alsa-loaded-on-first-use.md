# 0151. ALSA loaded on first use, so `kavach` starts without it

- **Status:** Accepted (a maintainer's choice, 2026-11-29)
- **Date:** 2026-11-29
- **Changes:** `runtime/audio` on Linux; amends [decision 0114](0114-sound-through-cpal.md) for Linux, and adds an `unsafe` exception to `AGENTS.md` section 8

## Context

`std.audio` (spec 14.27) plays and records sound through `cpal` ([decision 0114](0114-sound-through-cpal.md)). On Linux, `cpal` always links ALSA's `libasound.so.2`. The interpreter plays sound, so `kavach` itself needs that library to start, even for a program that never plays a sound.

The Linux archive of release 0.2.0 showed what that means (2026-11-26): on a server or in a slim container without `libasound2`, `kavach` fails at once with a loader error, before it reads the program. `install-kavach.sh` names the package to install, but a tool that refuses to start for a feature nobody asked for is wrong.

## Decision

- **On Linux, `runtime/audio` opens `libasound.so.2` the first time a program plays or records sound**, through `libloading`, which the build already has (Vulkan is loaded the same way, through `ash` and `wgpu-hal`). `kavach` no longer links ALSA, and neither does a native program with sound (0114 linked it only into those).
- **Our own small ALSA backend replaces `cpal`'s on Linux**: open the default PCM device, set the format, write or read frames on the audio thread. Windows and macOS keep `cpal` as before.
- **No ALSA on the machine is an ordinary error** of the call that needed sound, `Unavailable`, the same `AudioError` a machine without a sound device gives (14.27). Nothing fails before that call.
- **`unsafe` is allowed in `runtime/audio` for these calls only** (the loaded functions and the buffers passed to them), each with a `SAFETY:` comment, like `runtime/native` and `runtime/process`.

```kavach
use std.audio

fn main() ! AudioError uses Audio, Console {
    print("starts on any Linux machine")
    // Only here does Kavach look for ALSA; without it, this is Unavailable.
    const voice = try audio.voice()
}
```

## Consequences

- `kavach` starts on any Linux machine, with or without `libasound2`, and so does a native program until it plays or records sound.
- `install-kavach.sh` no longer needs to install ALSA; it can mention it for programs that play sound.
- About 300 lines of our own code and a small amount of `unsafe` replace a backend a library kept for us. ALSA's PCM interface has been stable for twenty years, so the code should rarely change.
- PulseAudio and PipeWire still work, as before: they serve ALSA's default device.

## Alternatives considered

- **A separate sound helper program**, linked with `cpal`, that `kavach` starts and streams sound to through a pipe. No `unsafe`, but the release ships one more file, and sound has a little more delay.
- **Leave it**: keep linking ALSA and ask servers to install `libasound2`. The fix stays far from the error, and the error comes before the program even runs.
- **`cpal`'s PulseAudio or PipeWire backends.** `cpal` links ALSA on Linux whatever backend is chosen, so this doesn't help.
- **Leave the symbols unresolved at link time and resolve them lazily.** It relies on linker behaviour that differs between toolchains, and a missing symbol would crash instead of giving an error.
