// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Drawing into windows and canvases (spec 14.24, decision 0106), by
//! number, as the interpreter and native code call it. A place is what
//! frames draw into: a screen, a surface on a window made from the
//! instance the program's device came from and sized to the window at
//! each frame; or a canvas, a texture of its own (spec 14.24.1). Either
//! may draw with several samples a pixel, resolved into the picture. A
//! frame is the place's next picture: what is drawn into it is recorded,
//! and `show` sends it; on a lost GPU, nothing (`lost.rs`).

use crate::Gpu;
use crate::devices::gpu;
use crate::present::{Present, present_mode, screen_options};
use crate::render::{Mask, State};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

/// What a place draws into: a window's surface, or a canvas's texture.
enum Kind {
    Surface {
        surface: wgpu::Surface<'static>,
        config: wgpu::SurfaceConfiguration,
        /// The window's number (`kavach_runtime_window`).
        window: i64,
    },
    Canvas {
        texture: wgpu::Texture,
        view: Arc<wgpu::TextureView>,
    },
}

struct Place {
    /// The device it draws on, as it was open when the place was made.
    gpu: &'static Gpu,
    kind: Kind,
    format: wgpu::TextureFormat,
    samples: u32,
    /// Its picture of several samples a pixel, and their size.
    multi: Option<(wgpu::TextureView, (u32, u32))>,
    /// Its depths and mask, made at the first draw needing them, and
    /// their size.
    depth: Option<(wgpu::TextureView, (u32, u32))>,
}

impl Place {
    fn size(&self) -> (u32, u32) {
        match &self.kind {
            Kind::Surface { config, .. } => (config.width, config.height),
            Kind::Canvas { texture, .. } => (texture.width(), texture.height()),
        }
    }
}

struct Frame {
    place: i64,
    /// The surface's picture, shown at `show`; none for a canvas.
    texture: Option<wgpu::SurfaceTexture>,
    view: wgpu::TextureView,
    encoder: wgpu::CommandEncoder,
    /// Whether its depths, and its mask, are still to be cleared.
    fresh: bool,
    fresh_mask: bool,
    /// How it draws now (spec 14.24.1).
    state: State,
    /// Its GPU time, when a trace is written (spec 14.12).
    timer: Option<crate::timers::Timer>,
    /// Its draws' words, sent with it.
    words: crate::upload::Words,
}

#[derive(Default)]
struct Drawing {
    places: HashMap<i64, Place>,
    frames: HashMap<i64, Frame>,
    next: i64,
}

fn drawing() -> MutexGuard<'static, Drawing> {
    static DRAWING: OnceLock<Mutex<Drawing>> = OnceLock::new();
    DRAWING
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Why nothing can be drawn (spec 14.24.3).
pub(crate) const NO_GPU: &str = "this machine has no GPU, not even a software one";

/// The samples a pixel a place may have: 1 or 4, which every GPU has.
fn samples_ok(samples: u32) -> Result<u32, String> {
    match samples {
        1 | 4 => Ok(samples),
        _ => Err(format!(
            "a picture has 1 or 4 samples a pixel, not {samples}"
        )),
    }
}

fn add(place: Place) -> i64 {
    let (g, format, samples) = (place.gpu, place.format, place.samples);
    let mut d = drawing();
    d.next += 1;
    let n = d.next;
    d.places.insert(n, place);
    drop(d);
    // Compiled here, on the program's thread, not on the window's.
    crate::pipelines::ready_for(g, format, samples);
    n
}

/// A screen on window number `n` of `kavach_runtime_window`, now `size`
/// pixels, with `options` (`screen_options`): its number, or why it
/// can't be drawn into. The surface is made on the window's own thread,
/// where every system gives its handle; the device opens before, so the
/// window's events don't wait for it.
pub fn screen_on(n: i64, size: (u32, u32), options: i64) -> Result<i64, String> {
    let (samples, present, latency) = screen_options(options);
    let samples = samples_ok(samples)?;
    if gpu().is_none() {
        return Err(NO_GPU.into());
    }
    drawing().places.retain(|_, p| {
        // A screen on a lost GPU lets go of the window for the new one.
        !(p.gpu.is_lost() && matches!(p.kind, Kind::Surface { window, .. } if window == n))
    });
    let window = n;
    let shown = (present, latency);
    let place = kavach_runtime_window::with_window(n, move |w| surface(w, window, size, shown))
        .unwrap_or_else(|| Err("the window is closed".into()))?;
    Ok(add(Place { samples, ..place }))
}

/// A place on `window`, number `number`, now `size` pixels, showing its
/// frames as `present` asks, with at most `latency` waiting; or why it
/// can't be drawn into.
fn surface(
    window: impl Into<wgpu::SurfaceTarget<'static>>,
    number: i64,
    size: (u32, u32),
    (present, latency): (Present, u32),
) -> Result<Place, String> {
    let g = gpu().ok_or(NO_GPU)?;
    let surface = g
        .instance
        .create_surface(window)
        .map_err(|e| e.to_string())?;
    let caps = surface.get_capabilities(&g.adapter);
    // The colors programs give are in sRGB, as screens show them.
    let format = (caps.formats.iter().copied())
        .find(wgpu::TextureFormat::is_srgb)
        .or_else(|| caps.formats.first().copied())
        .ok_or("the GPU can't draw into this window")?;
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: size.0.max(1),
        height: size.1.max(1),
        present_mode: present_mode(present, &caps.present_modes),
        desired_maximum_frame_latency: latency,
        alpha_mode: alpha_mode(&caps.alpha_modes, number),
        view_formats: Vec::new(),
        color_space: wgpu::SurfaceColorSpace::Auto,
    };
    surface.configure(&g.device, &config);
    Ok(Place {
        gpu: g,
        kind: Kind::Surface {
            surface,
            config,
            window: number,
        },
        format,
        samples: 1,
        multi: None,
        depth: None,
    })
}

/// How window `number`'s pictures are put together with what is behind
/// it: as premultiplied when it is transparent (spec 14.22.3) and the GPU
/// can, else the first way the GPU offers (opaque, on most).
fn alpha_mode(offered: &[wgpu::CompositeAlphaMode], number: i64) -> wgpu::CompositeAlphaMode {
    use wgpu::CompositeAlphaMode as M;
    let wanted: &[M] = if kavach_runtime_window::transparent(number) {
        &[M::PreMultiplied, M::Inherit]
    } else {
        &[]
    };
    (wanted.iter().find(|m| offered.contains(m)).copied())
        .or_else(|| offered.first().copied())
        .unwrap_or(M::Auto)
}

/// Screen `n`'s present mode, as `Present` names it, and its colour
/// format, as `wgpu` names it (spec 14.24.2); empty names for no screen.
pub fn screen_info(n: i64) -> [String; 2] {
    match drawing().places.get(&n) {
        Some(Place {
            kind: Kind::Surface { config, .. },
            format,
            ..
        }) => [
            crate::present::name(config.present_mode).into(),
            format!("{format:?}"),
        ],
        _ => [String::new(), String::new()],
    }
}

/// A canvas `width` × `height` pixels of `samples` a pixel, cleared to
/// transparent black: its number, or why there is none (spec 14.24.1).
pub fn canvas(width: u32, height: u32, samples: u32) -> Result<i64, String> {
    let samples = samples_ok(samples)?;
    let most = crate::texture::MOST;
    if !(1..=most).contains(&width) || !(1..=most).contains(&height) {
        return Err(format!(
            "a canvas is 1 to {most} pixels wide and high, not {width} × {height}"
        ));
    }
    let g = gpu().ok_or(NO_GPU)?;
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let texture = g.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("kavach canvas"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = Arc::new(texture.create_view(&wgpu::TextureViewDescriptor::default()));
    Ok(add(Place {
        gpu: g,
        kind: Kind::Canvas { texture, view },
        format,
        samples,
        multi: None,
        depth: None,
    }))
}

/// Canvas `n`'s device, texture and view.
fn canvas_parts(n: i64) -> Result<(&'static Gpu, wgpu::Texture, Arc<wgpu::TextureView>), String> {
    match drawing().places.get(&n) {
        Some(Place {
            gpu,
            kind: Kind::Canvas { texture, view },
            ..
        }) => Ok((*gpu, texture.clone(), Arc::clone(view))),
        _ => Err("the canvas is gone".into()),
    }
}

/// Canvas `n`'s pixels as its last frame shown left them: four bytes a
/// pixel, in sRGB, row by row from the top.
pub fn canvas_pixels(n: i64) -> Result<Vec<u8>, String> {
    let (g, texture, _) = canvas_parts(n)?;
    if g.is_lost() {
        return Err(crate::lost::LOST.into());
    }
    crate::picture::read_back(g, &texture, 4)
}

/// Canvas `n` as a texture for fragment fns to read: its number.
pub fn canvas_texture(n: i64, nearest: bool) -> Result<i64, String> {
    let (g, _, view) = canvas_parts(n)?;
    let sampling = crate::texture::Sampling {
        nearest,
        ..Default::default()
    };
    Ok(crate::texture::keep(g, view, None, sampling, 4))
}

/// A picture of `samples` a pixel, `size` pixels, in `format`.
fn multisampled(
    g: &Gpu,
    format: wgpu::TextureFormat,
    size: (u32, u32),
    samples: u32,
) -> wgpu::TextureView {
    let texture = g.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("kavach samples"),
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

/// The next picture of place `n`, a screen whose window is now `width` ×
/// `height` pixels or a canvas: its number, or why there is none now
/// (try again next frame), `lost::LOST` when its GPU was lost.
pub fn frame(n: i64, width: u32, height: u32) -> Result<i64, String> {
    let mut d = drawing();
    let place = d.places.get_mut(&n).ok_or("the screen is closed")?;
    let g = place.gpu;
    crate::lost::at_frame(g);
    if g.is_lost() {
        return Err(crate::lost::LOST.into());
    }
    let (texture, view) = match &mut place.kind {
        Kind::Canvas { view, .. } => (None, (**view).clone()),
        Kind::Surface {
            surface, config, ..
        } => {
            if width == 0 || height == 0 {
                return Err("the window is minimized".into());
            }
            if (config.width, config.height) != (width, height) {
                config.width = width;
                config.height = height;
                surface.configure(&g.device, config);
            }
            let texture = match surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(t)
                | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
                other => {
                    // Lost or out of date: configured again, for the next try.
                    surface.configure(&g.device, config);
                    return Err(format!("no picture this time: {other:?}"));
                }
            };
            let view = (texture.texture).create_view(&wgpu::TextureViewDescriptor::default());
            (Some(texture), view)
        }
    };
    let size = place.size();
    if place.samples > 1 && place.multi.as_ref().is_none_or(|(_, s)| *s != size) {
        let multi = multisampled(g, place.format, size, place.samples);
        place.multi = Some((multi, size));
    }
    let mut encoder = g
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("kavach frame"),
        });
    let timer = crate::timers::start(&g.device, &mut encoder, "gpu frame");
    d.next += 1;
    let f = d.next;
    d.frames.insert(
        f,
        Frame {
            place: n,
            texture,
            view,
            encoder,
            fresh: true,
            fresh_mask: true,
            state: State::default(),
            timer,
            words: Default::default(),
        },
    );
    Ok(f)
}

/// Fills frame `f` with one color, red, green, blue and opacity each
/// from 0 to 1, with every depth at 1 and an empty mask.
pub fn clear(f: i64, [r, g, b, a]: [f64; 4]) {
    let mut d = drawing();
    let Drawing { places, frames, .. } = &mut *d;
    let Some(frame) = frames.get_mut(&f) else {
        return;
    };
    let Some(place) = places.get(&frame.place).filter(|p| !p.gpu.is_lost()) else {
        return;
    };
    (frame.fresh, frame.fresh_mask) = (true, true);
    let color = wgpu::Color { r, g, b, a };
    let (view, resolve) = match &place.multi {
        Some((multi, _)) => (multi, Some(&frame.view)),
        None => (&frame.view, None),
    };
    let pass = frame
        .encoder
        .begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("kavach clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: resolve,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(color),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
    drop(pass);
}

/// Changes how frame `f` draws from now on (spec 14.24.1): `what` 0 its
/// clip (`values` `x`, `y`, width and height, or none for no clip), 1
/// premultiplied blending (`values[0]` 1 or 0), 2 its use of the mask
/// (`values[0]`, `Mask`'s number), 3 its mask emptied.
pub fn set_state(f: i64, what: i64, values: &[i64]) {
    let mut d = drawing();
    let Some(frame) = d.frames.get_mut(&f) else {
        return;
    };
    let first = values.first().copied().unwrap_or(0);
    let fit = |v: i64| u32::try_from(v.max(0)).unwrap_or(u32::MAX);
    match what {
        0 => {
            frame.state.clip = match values {
                [x, y, w, h] => Some([fit(*x), fit(*y), fit(*w), fit(*h)]),
                _ => None,
            }
        }
        1 => frame.state.premultiplied = first != 0,
        2 => frame.state.mask = Mask::of(first),
        _ => frame.fresh_mask = true,
    }
}

/// Makes `draw` into frame `f` (spec 15.3), with the place's depths and
/// mask when it needs them.
pub fn draw(f: i64, draw: crate::render::Draw<'_>) -> Result<(), String> {
    let mut d = drawing();
    let Drawing { places, frames, .. } = &mut *d;
    let frame = frames.get_mut(&f).ok_or("the frame is gone")?;
    let place = places.get_mut(&frame.place).ok_or("the screen is closed")?;
    if place.gpu.is_lost() {
        return Ok(()); // the next frame says so
    }
    if let Kind::Canvas { view, .. } = &place.kind
        && draw
            .textures
            .iter()
            .any(|t| crate::texture::is_view(*t, view))
    {
        return Err("a canvas can't be read by a draw into itself".into());
    }
    let size = place.size();
    if crate::render::needs_depth(draw.pipeline, &frame.state)
        && place.depth.as_ref().is_none_or(|(_, s)| *s != size)
    {
        let view = crate::texture::depth(place.gpu, size.0, size.1, place.samples);
        place.depth = Some((view, size));
        (frame.fresh, frame.fresh_mask) = (true, true);
    }
    let (view, resolve) = match &place.multi {
        Some((multi, _)) => (multi, Some(&frame.view)),
        None => (&frame.view, None),
    };
    let target = crate::render::Target {
        gpu: place.gpu,
        view,
        resolve,
        format: place.format,
        samples: place.samples,
        size,
        depth: (place.depth.as_ref()).map(|(v, _)| (v, frame.fresh, frame.fresh_mask)),
        state: frame.state,
    };
    let deep = crate::render::has_depth(draw.pipeline);
    crate::render::draw_into(target, &mut frame.encoder, &mut frame.words, draw)?;
    frame.fresh &= !deep;
    frame.fresh_mask &= frame.state.mask == Mask::Off;
    Ok(())
}

/// Sends what was drawn into frame `f`, and puts a screen's on the
/// screen, which answers a `Redraw` its window's event loop waits on
/// (spec 14.22).
pub fn show(f: i64) {
    let mut d = drawing();
    let Some(mut frame) = d.frames.remove(&f) else {
        return;
    };
    let place = d.places.get(&frame.place);
    let window = match place.map(|p| &p.kind) {
        Some(Kind::Surface { window, .. }) => Some(*window),
        _ => None,
    };
    let g = place.map(|p| p.gpu).filter(|g| !g.is_lost());
    drop(d);
    if let Some(g) = g {
        if let Some(t) = &frame.timer {
            crate::timers::stop(&mut frame.encoder, t);
        }
        frame.words.send();
        g.queue.submit([frame.encoder.finish()]);
        crate::timers::sent(&g.device, &g.queue, frame.timer);
        if let Some(texture) = frame.texture {
            g.queue.present(texture);
        }
    }
    if let Some(w) = window {
        kavach_runtime_window::frame_shown(w);
    }
}

/// Lets frame `f` go: a frame not shown is thrown away.
pub fn drop_frame(f: i64) {
    drawing().frames.remove(&f);
}

/// Lets place `n` go, with any frame of it not shown.
pub fn close(n: i64) {
    let mut d = drawing();
    d.frames.retain(|_, f| f.place != n);
    d.places.remove(&n);
}
