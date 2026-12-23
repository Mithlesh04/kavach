# 14.24 std.gpu

Drawing with the GPU in a window (14.22): a thin typed layer over what GPUs have, with shaders written in Kavach (15.3). A renderer, a scene graph or a game framework is a package built on it ([decision 0106](../../decisions/0106-drawing-on-the-gpu.md)). Drawing is a change to the program's own windows, so it needs `Window` (8.1).

```kavach
use std.window
use std.gpu

fn main() ! Error uses Window {
    const win = try window.open("Hello", 640, 480)
    const screen = try gpu.screen(win)
    let open = true
    while open {
        for e in win.poll() {
            match e {
                Event.Closed => {
                    open = false
                },
                _ => {},
            }
        }
        const frame = try screen.frame()
        frame.clear(0.1, 0.2, 0.3)
        frame.show()
    }
}
```

| Function or method | Gives |
|---|---|
| `gpu.screen(win) -> Screen ! GpuError` | What draws into the window `win`, using the program's GPU |
| `gpu.screen(win, samples: 4) -> Screen ! GpuError` | The same, each pixel drawn from 4 samples, so edges are smooth (14.24.1) |
| `gpu.screen(win, present: Present.Mailbox) -> Screen ! GpuError` | The same, showing its frames as `present` says: `Vsync`, the default, `Mailbox` or `Immediate` (14.24.2) |
| `gpu.screen(win, latency: 1) -> Screen ! GpuError` | The same, with at most `latency` frames waiting to be shown: 1 to 3, 2 when left out (14.24.2) |
| `gpu.screen(win, hdr: true) -> Screen ! GpuError` | The same, showing colours brighter than white where the monitor is in HDR now, and an ordinary screen elsewhere (14.24.2) |
| `screen.present_mode: Present`, `screen.format: String` | The present mode the screen got, after any fall back, and the colour format of its pictures, as `wgpu` names it: `"Bgra8UnormSrgb"` (14.24.2) |
| `screen.hdr: Bool` | Whether the screen got HDR: `true` only when it asked for it and the monitor shows it (14.24.2) |
| `screen.frame() -> Frame ! GpuError` | The next picture to draw, as big as the window is now. With `Present.Vsync`, the default, it waits for the screen's next refresh when the last picture isn't shown yet, so a loop of frames runs at the screen's rate (14.24.2). In every present mode it is a wait (9.7): the other tasks ready take their turn first |
| `frame.clear(r, g, b)` | Fills the picture with one color; each part is a `Float32` from 0 to 1, and a part outside that is a contract failure |
| `frame.clear(r, g, b, a)` | The same with opacity `a`, from 0 to 1; 1 when left out. Below 1, what is behind shows through a transparent window (14.22.3), and a canvas keeps it: `frame.clear(0.0, 0.0, 0.0, 0.0)` |
| `frame.draw(pipeline, vertices)` | Draws `vertices` through `pipeline` (15.3) |
| `frame.draw(pipeline, vertices, instances: items)` | The same once for each item of `items`, which the vertex fn gets as its second parameter |
| `frame.draw(pipeline, vertices, instances: items, shared: value)` | The same, `value` given to every vertex as the vertex fn's last parameter; lists it holds are read by index (15.3) |
| `frame.draw(pipeline, vertices, textures: [t])` | The same, the fragment fn reading the textures `t` (15.3) |
| `frame.draw(pipeline, vertices, indices: corners)` | Triangles of the vertices that `corners`, a `[UInt32]`, names by their place in `vertices`: each three make a triangle, so a corner two triangles share is one vertex |
| `frame.draw(pipeline, vertices, draws: commands)` | The draws a list of `DrawCommand`s says, each its own vertices or indices and instances: usually a list a `gpu kernel fn` wrote, read where it is on the GPU (15.7) |
| `DrawCommand(count:, instances:, first:, base:, first_instance:)` | One draw of `draws:`: `count` vertices (or indices) from `first`, `base` added to each index, `instances` instances from `first_instance` (15.7) |
| `frame.show()` | Puts the picture on the screen |
| `gpu.pipeline(vertex_fn, fragment_fn) -> Pipeline<V, I, S, T>` | A pipeline drawing triangles with a `gpu vertex fn` and a `gpu fragment fn` (15.3). `V`, `I` and `S` are what the vertex fn takes; `NoInput`, an empty record, stands for an instance or shared value it doesn't take. `T` is `Texture` when the fragment fn takes textures, and `NoInput` when not. It is compiled for the GPU when it is made, or when a screen opens, never in the middle of a frame |
| `gpu.pipeline(vertex_fn, fragment_fn, depth: true)` | The same, drawing a pixel only where it is nearer than what is there (15.3) |
| `gpu.pipeline(vertex_fn, fragment_fn, shape: Shape.Lines)` | The same, drawing a line of each two vertices, or with `Shape.Points` a point of each one, instead of triangles (15.3) |
| `gpu.pipeline(vertex_fn, fragment_fn, blend: Blend.Add)` | The same, adding its colours to what is there, or with `Blend.Multiply` multiplying it, instead of drawing over it (15.3) |
| `gpu.texture(width, height, pixels) -> Texture ! GpuError` | A picture for fragment fns to read (15.3): `pixels` is a `[UInt8]`, four for each pixel (red, green, blue and opacity, in sRGB), row by row from the top. Another length than `width * height * 4` is a panic |
| `gpu.texture(width, height, pixels, channels: 1)` | A texture of one byte a pixel: a value from 0 to 1, not a colour, as a glyph atlas's coverage (14.24.1) |
| `gpu.texture(width, height, pixels, nearest: true)` | A texture sampled to the nearest pixel, not blended between pixels (14.24.1) |
| `gpu.texture(width, height, pixels, edges: Edges.Repeat)` | A texture read again past its edges, or with `Edges.Mirror` read mirrored, as a floor's tiles are (15.3) |
| `gpu.texture(width, height, pixels, mipmaps: true)` | A texture with smaller copies of itself that the GPU makes, so it is drawn small or far without flicker (14.24.1) |
| `gpu.texture(width, height, pixels, layers: 6)` | A texture of several pictures of one size, one after another in `pixels`: 1 to 256 layers. Six square layers are also a cube map (15.3) |
| `gpu.texture16(width, height, pixels, channels: 4) -> Texture ! GpuError` | A texture of 16-bit parts, for heightmaps and normal maps: `pixels` is a `[UInt16]`, four for each pixel or one (`channels: 1`), as an `Image16` holds them (14.29); values, not colours (14.24.1) |
| `gpu.update(t, x, y, width, height, pixels)` | Changes part of texture `t`, an `inout` parameter (3.9): from pixel `x`, `y`, `width` × `height` pixels (14.24.1) |
| `gpu.compressed_texture(file) -> Texture ! GpuError` | A texture of the compressed blocks in a KTX2 file's bytes, given to the GPU as they are, mip levels and all: 4 to 8 times less of its memory than `gpu.texture`'s pixels. The blocks are BC1 to BC7, which desktop GPUs read, or ASTC 4×4, which phones read; width and height are each a multiple of 4. A file may be supercompressed with Zstandard: each mip level is decompressed before the GPU gets it. A file that isn't such a KTX2 file, or one supercompressed another way (Basis Universal), is `BadTexture`; a GPU that can't read its blocks is `Unavailable`. Only the GPU reads it, so `sample` on the CPU is a panic (a contract). It takes `edges:` as `gpu.texture` does |
| `texture.width`, `texture.height: Int` | Its size in pixels |
| `texture.channels: Int`, `texture.nearest: Bool`, `texture.edges: Edges` | Its channels, 4 or 1, whether it is sampled to the nearest pixel, and what is past its edges, as it was made |
| `texture.bits: Int` | Bits a part: 16 for `gpu.texture16`'s, 8 for every other texture |
| `texture.sample(u, v) -> (Float32, Float32, Float32, Float32)` | The texture's color at `u` (0 left, 1 right) and `v` (0 top, 1 bottom), blended between the nearest pixels; in a `gpu fragment fn` and on the CPU alike. The colour is linear, the sRGB pixels turned linear as the GPU reads them, and a spot past an edge read as its `edges` say (15.3) |
| `texture.mipmaps: Bool` | Whether it has mipmaps, as it was made |
| `texture.layers: Int` | Its layers, as it was made: 1 unless `layers:` was given |
| `texture.sample(u, v, layer)` | The same in layer `layer`, an `Int32`: below 0 the first, past the last the last (15.3) |
| `texture.store(x, y, colour)` | In a `gpu kernel fn`, on a texture it takes `inout`: sets pixel `x`, `y` of its first layer to `colour`, four linear `Float32`s, in the GPU's copy that draws read (15.7) |
| `texture.sample_dir(x, y, z) -> (Float32, Float32, Float32, Float32)` | A cube map's colour in direction `(x, y, z)` from its middle (15.3); on a texture that isn't 6 square layers, a panic (a contract) |
| `gpu.limits() -> GpuLimits ! GpuError` | What the GPU that draws can do, and which GPU that is: one drawing fell back to too (14.24.5) |
| `texture.sample_compare(u, v, depth) -> Float32` | In a `gpu fragment fn`, for a canvas's depths: 1 where `depth` is as near as the depth kept at `u`, `v` or nearer, 0 where it is farther, and between near an edge (15.3). Only the GPU reads depths: on the CPU it is a panic (a contract) |
| `gpu.devices() -> [GpuDevice]` | Each GPU the program could use, the best first, as `system.gpus()` lists them (14.25): `GpuDevice(index:, name:, vendor:, kind:, backend:)`, `index` its number from 0, the rest as `GpuInfo`'s. Needs `Gpu` |
| `gpu.on(device) { … }` | The block, with its GPU work on `device` (15.6): a block given to a call (4.8). Needs `Gpu` |
| `gpu.run(kernel, n, args…)` | Runs the `gpu kernel fn` `kernel` for each number from 0 to `n - 1`, with `args` as its other parameters; its `inout` lists change, and stay in GPU memory (15.7). It doesn't wait for the GPU, and needs no capability. |
| `gpu.atomic_add(xs[j], v)`, `gpu.atomic_min`, `gpu.atomic_max` | In a `gpu kernel fn`: changes the item `xs[j]` of an `inout` list of `Int32`s or `UInt32`s (or `Int`s or `UInt64`s, with `atomics64`, 15.8) safely while other items change it too, and gives its old value (15.7) |
| `gpu.compare_exchange(xs[j], expected, new) -> (T, Bool)` | In a `gpu kernel fn`: sets `xs[j]` to `new` if it is `expected`, and gives the old value and whether it was set (15.7) |
| `gpu.features() -> GpuFeatures` | What the program's GPU has that only some GPUs have: `subgroups` and `atomics64` (15.8). Needs no capability |
| `gpu.subgroup_add(x)`, `subgroup_exclusive_add`, `subgroup_min`, `subgroup_max`, `subgroup_all`, `subgroup_any` | In a `gpu kernel fn`, on a GPU with subgroups: a value from every number of the subgroup that runs the call (15.8) |

- `GpuError` is `Unavailable(reason: String)`: there is no GPU, not even a software one (14.24.3), or the window can't be drawn into, as on a server with no screen; or `BadTexture(reason: String)`: a KTX2 file that can't be read; or `Lost(reason: String)`: the GPU was lost, and the screen or canvas with it (14.24.6). A frame that can't be had (the window is minimized, or its surface was lost) is `Unavailable` too; the next `frame()` tries again.
- A frame not shown before its last holder ends is thrown away: nothing reaches the screen.
- A window is drawn either by a screen or by `win.present`'s pixels (14.22.5), never both: `gpu.screen` on a window that was given pixels is a panic (a contract).
- The vertices are a list of a record type; without `indices:`, each three make a triangle. An index past the last vertex is a panic, before anything is drawn. A draw draws over what the frame already holds, blending by opacity.
- A list that a GPU `map` made, and that is still in GPU memory (15.2), is drawn from there with nothing copied, as vertices or as instances: a particle swarm moved by a `map` each frame is drawn where it is, and never comes back to the CPU.
- A list a draw used, as vertices, instances, indices or commands, stays in GPU memory while the program holds it, so drawing it again unchanged sends nothing and checks no index again (15.7). Setting some of its items (`ground[3] = c`) sends only those items. A list a `gpu.run` wrote is drawn where it is, as a `map`'s is:

```kavach
gpu.run(move, dots.len(), dots, 0.016)       // writes dots in GPU memory
frame.draw(swarm, quad, instances: dots)     // drawn from there: nothing copied
frame.draw(scene, ground)                    // a mesh drawn every frame: sent once
```

- `frame.draw` without `instances:` or `shared:` that its pipeline's vertex fn takes is a compile error.
- **Shaders are checked when the program is built.** `kavach build` (and `kavach run --native`) reads every shader the compiler writes, each pipeline's and each GPU `map`'s kernel (15.2), and checks it as the GPU will ([decision 0216](../../decisions/0216-shaders-checked-at-build.md)). One the GPU would refuse, or a pipeline whose shaders couldn't be written, is a build error at the Kavach line that made it, not a failure while the program draws. A refused shader is a bug in Kavach, never in the program: the error says so.
- A texture's width and height are each 1 to 8192 pixels.
- **Loading in another task.** `gpu.texture`, `gpu.compressed_texture`, `gpu.update` and canvases work in any task, of any kind (9.8), so a game loads between its frames. A texture's pixels go to the GPU from the task that makes it, at once, not with the next frame: a frame that draws it later doesn't wait for them. A `Texture` crosses tasks as any value does: the copies are one texture, let go of when the last holder's block ends (6.1, 9.1). Tasks take turns (9.7), and `screen.frame()` is a wait: the loading task runs there, while the frame loop only draws. For a maintainer's review: the frame is a wait in every present mode, so a program runs the same in each; the other ways were (b) a task running ahead (9.8) making textures while the frames run, and (c) the frame loop sleeping or taking from a channel itself. A list a loading task drew stays in GPU memory in the task that gets it (15.7):

```kavach
fn load(names: [String], send: Sender<Texture>) ! Error uses Fs, Window {
    for name in names {
        const img = try image.decode(try fs.read_bytes(name))
        send.put(try gpu.texture(img.width, img.height, img.pixels))
    }
    send.close()
}

const (send, receive) = Channel<Texture>(capacity: 8)
const loading = spawn thread load(names, send)     // runs at each screen.frame()
// in each frame, before its draws: a texture loaded since the last one
if let t = receive.try_take() {
    textures.push(t)
}
```

- Choosing a GPU (15.6) needs `Gpu`, not `Window`: `gpu.devices()` and `gpu.on` draw nothing. `GpuKind` is `std.system`'s.
- `gpu.screen_id`, `screen_info_id`, `limits_id`, `features_id`, `frame_id`, `clear_id`, `show_id`, `state_id`, `canvas_id`, `canvas_pixels_id`, `canvas_texture_id`, `texture_id`, `update_id`, `store_id` and `close_id` are what these are built on, by number.
- Under `kavach test`, a screen on a fake window (11.5) draws nowhere: its frames are accepted and dropped. Canvases are the real ones, so a test reads back what it drew (14.24.1).

## 14.24.1 Drawing for user interfaces

A user interface draws thousands of small shapes a frame: rectangles with rounded corners, text from a glyph atlas (14.31), pictures. It needs to clip them to a scrolled box, draw into a picture to reuse, and keep a glyph atlas growing as text is typed. These are what `std.gpu` gives for it.

```kavach
use std.gpu

fn panel(frame: Frame, ui: Ui) uses Window {
    frame.set_clip(ui.x, ui.y, ui.width, ui.height)   // the scrolled box
    frame.set_mask(Mask.Write)
    frame.draw(ui.rounded, ui.box)                   // marks the box's rounded shape
    frame.set_mask(Mask.Inside)
    frame.draw(ui.text, ui.quads, textures: [ui.atlas])   // only inside it
    frame.set_mask(Mask.Off)
    frame.clear_clip()
}
```

**How a frame draws.** A frame keeps a state that every draw after it follows, until it is changed; a new frame starts with none of it:

| Method | From now on |
|---|---|
| `frame.set_clip(x, y, width, height)` | Draws change only the pixels inside this rectangle, in pixels from the frame's top left. A rectangle past the frame's edges is cut to them; one of no pixels draws nothing |
| `frame.clear_clip()` | Draws change any pixel again |
| `frame.set_premultiplied(on)` | Draws blend their colours as premultiplied: the fragment fn's red, green and blue are already multiplied by its opacity, as a picture of soft edges keeps them. Off at first: a colour is blended by its opacity, as before |
| `frame.set_mask(mask)` | Draws use the frame's mask: `Mask.Off`, not at all (at first); `Mask.Write`, a draw marks the pixels where its fragment fn gives an opacity above 0, and colours none; `Mask.Inside`, it draws only on marked pixels; `Mask.Outside`, only on others |
| `frame.clear_mask()` | Unmarks every pixel. `frame.clear` unmarks them too |

- The mask is one mark a pixel: marking an area twice marks it once. So a box with rounded corners clips its contents the same way a rectangle does with `set_clip`, which is cheaper.
- `set_clip` with a negative number is a panic (a contract).
- A pipeline is compiled ahead in its usual form (14.24). Its first draw with premultiplied blending or a mask compiles that form then: draw it once while a program loads, so no frame waits for it.
- `KAVACH_PAR_LOG=1` notes each form compiled at its first draw, with the pipeline's number, the picture's colour format and samples a pixel, and the blending and mask when they are used: `kavach: pipeline 3 was compiled during a frame (Bgra8UnormSrgb, 4 samples, mask Inside); the frame waited for it`. A game finds this way the forms to draw once before its first frame.
- `KAVACH_PAR_LOG=1 kavach build` lists every pipeline the program can make, each `gpu.pipeline` call with its fns and its place, then the forms a pipeline can be compiled in at its first draw: premultiplied blending if a frame's `set_premultiplied` is given anything but `false`, each mask `set_mask` is given (all three when the mask isn't written out as `Mask.Write`, `Mask.Inside` or `Mask.Outside`), and each mask with premultiplied blending. Each form a note gives while the program runs is one of them, so a game knows before it runs which forms to draw once while it loads:

```
kavach: pipeline (place, solid) at shop.kav:56, compiled ahead in its usual form
kavach: pipeline (place_painted, painted) at shop.kav:57, compiled ahead in its usual form
kavach: forms a pipeline is compiled in at its first draw in them: mask Write; mask Inside; mask Outside
```

**Smooth edges.** `gpu.screen(win, samples: 4)` and `gpu.canvas(width, height, samples: 4)` draw each pixel from 4 samples, which are blended when the frame is shown, so a triangle's edge is smooth instead of stepped. It costs the GPU about four times the memory for the picture. Any other number than 1 or 4 is a panic (a contract). A picture's depths and mask have the same samples.

**Canvases.** A canvas is a picture off the screen, drawn as a window is, then read back or drawn from:

| Function or method | Gives |
|---|---|
| `gpu.canvas(width, height) -> Canvas ! GpuError` | A canvas `width` × `height` pixels (1 to 8192 each), every pixel transparent black: all four parts 0 |
| `canvas.frame() -> Frame ! GpuError` | The next picture to draw into it; `frame.show()` finishes the drawing, which then shows in its pixels and its texture |
| `canvas.pixels() -> [UInt8]` | Its pixels as its last frame shown left them: four for each pixel (red, green, blue and opacity, in sRGB), row by row from the top. It waits for the GPU |
| `canvas.texture() -> Texture` | The canvas as a texture for fragment fns to read, which changes as the canvas is drawn into; `nearest: true` samples it to the nearest pixel. Only the GPU reads it: `sample` on the CPU is a panic (a contract), as for a compressed texture |
| `gpu.canvas(width, height, format: PixelFormat.Float16)` | A canvas whose pixels are floats, not bytes: for colours past white and for values that aren't colours (below) |
| `canvas.frame(also: [b, c])` | The next picture to draw into it and into canvases `b` and `c` at once, for a fragment fn giving several colours (below) |
| `canvas.floats() -> [Float32]` | A canvas of floats' pixels as its last frame shown left them: four for each pixel (red, green, blue and opacity, linear), row by row from the top. It waits for the GPU |
| `canvas.depths() -> Texture` | The canvas's depths (15.3) as a texture a fragment fn compares with, `sample_compare`, as a shadow map is read (15.3). It changes as the canvas is drawn into. Only the GPU reads it. A canvas of 4 samples a pixel keeps a depth for each sample, and has none to give: a panic (a contract) |
| `canvas.width`, `canvas.height: Int` | Its size in pixels |
| `canvas.samples: Int`, `canvas.format: PixelFormat` | Its samples a pixel and its format, as it was made |

- A draw into a canvas that reads the canvas's own texture is a panic: a picture can't be read while it is drawn.
- A canvas's frame is a `Frame` like a screen's, with all its methods. It doesn't wait for the screen's refresh.
- A canvas needs `Window`, as every drawing does (14.24); it opens no window, so it works where no screen is, given a GPU.

**Canvases of floats.** A canvas of bytes keeps each part of a colour from 0 to 1, in 256 steps of sRGB. A lit scene's colours go past white and are made to fit the screen only at the end (tone mapping); a later pass's normals and positions are not colours at all. A canvas made with `format:` keeps floats:

```kavach
const lit = try gpu.canvas(1280, 720, format: PixelFormat.Float16)
```

| `PixelFormat` | Each pixel | Bytes | Use |
|---|---|---|---|
| `PixelFormat.Srgb8` (the default) | red, green, blue and opacity, 8 bits each, in sRGB, from 0 to 1 | 4 | what is shown or saved |
| `PixelFormat.Float16` | red, green, blue and opacity, 16-bit floats, linear: from -65504 to 65504 | 8 | HDR colours, normals, positions |
| `PixelFormat.Float11` | red and green 11-bit floats, blue a 10-bit float, linear, from 0 to 65024; no opacity | 4 | HDR colours in half the memory |

- A fragment fn's colour goes into a canvas of floats as it is: linear, not made sRGB, and not cut to 0 to 1. `Float11` keeps no sign: a part below 0 is 0. Blending works on the floats as on bytes (15.3).
- A float keeps few digits: a 16-bit float about 3 (2000.3 is kept as 2000.0, as its steps are 1 apart from 1024 to 2048), an 11-bit float about 2, a 10-bit float fewer.
- `canvas.floats()` reads a canvas of floats back, with a `Float11` canvas's opacity 1. `canvas.pixels()` on a canvas of floats, and `canvas.floats()` on one of bytes, is a panic (a contract).
- `canvas.texture()` of a canvas of floats samples its floats as they are, so a fragment fn reading it gets colours past 1, and makes them fit the screen itself.
- Every GPU draws into `Float16`. A GPU that can't draw into `Float11` makes `gpu.canvas` fail with `Unavailable`.

**Several pictures at once.** Deferred shading draws a scene once into several canvases, each pixel's colour into one and its normal into another, then lights the picture from them. `canvas.frame(also: [b, c])` draws into the canvas and the canvases `also` at once: a fragment fn giving a record of colours (15.3) puts its first field into the canvas and the others into `also`, in order:

```kavach
const albedo = try gpu.canvas(640, 360)
const normals = try gpu.canvas(640, 360, format: PixelFormat.Float16)
const frame = try albedo.frame(also: [normals])
frame.clear(0.0, 0.0, 0.0, 0.0)
frame.draw(surfaces, mesh)   // its fragment fn gives a Surface(color:, normal:)
frame.show()
```

- `also` has at most 3 canvases, so a frame draws into at most 4 pictures, as every GPU can. Each is as wide and as high as the canvas, with as many samples, and each is another canvas than the canvas and the rest. Anything else is a panic (a contract). Their formats may differ.
- A draw into such a frame goes through a pipeline whose fragment fn gives as many colours as the frame has pictures; another number is a panic. A fragment fn of one colour draws into a frame of one picture.
- `frame.clear` clears every picture of the frame to its colour. The frame's depths and mask are its canvas's. `frame.show()` finishes the drawing into all of them, and each canvas's pixels and texture show what it got.
- A draw that reads any of the frame's canvases' textures, or the depths of its canvas, is a panic, as for the canvas itself.
- A pipeline drawing several colours is compiled at its first draw, for the formats of the pictures it draws into: draw it once while the program loads. `KAVACH_PAR_LOG=1` names the other pictures' formats too: `(Rgba8UnormSrgb, 1 sample, also Rgba16Float)`.

**Textures for text and pictures.**

- **One channel.** `gpu.texture(width, height, pixels, channels: 1)` takes one byte a pixel, a quarter of the memory of four. `sample` gives its value as red, `(value, 0.0, 0.0, 1.0)`, as GPUs read one channel; the value is not a colour, so it is not changed from sRGB. A glyph atlas's coverage (14.31) is one channel: take each pixel's first part.
- **16-bit parts.** `gpu.texture16(width, height, pixels, channels: 4)` takes a `[UInt16]`, each part 0 to 65,535, with `channels` and `nearest` as `gpu.texture` takes them: a heightmap's 65,536 heights, or a normal map's fine directions, which 8 bits a part would round to 256 steps. It takes twice the GPU memory of 8 bits a part. `sample` gives each part as `part / 65_535`, a value from 0 to 1 as it is, not changed from sRGB, on the GPU and on the CPU alike: GPUs have no sRGB format of 16 bits, and a heightmap or a normal map holds values, not colours (for a maintainer's review). A one-channel texture gives its value as red, as with 8 bits. A GPU that can't read 16-bit textures gives `GpuError.Unavailable`; Vulkan, Direct3D 12 and Metal GPUs can. `gpu.update` on a 16-bit texture is a panic (a contract): changing part of one is an open question.

```kavach
const map = try image.decode16(try fs.read_bytes("height.png"))
// A heightmap's height is its red part: one channel on the GPU.
const heights = (0..map.width * map.height).map(k => map.pixels[k * 4])
const ground = try gpu.texture16(map.width, map.height, heights, channels: 1)
print(ground.bits)   // 16
```

- **Nearest pixel.** A texture made with `nearest: true` is sampled to the pixel under the spot, not blended between the four nearest, on the GPU and by `sample` on the CPU alike: for pixel art, and for an exact glyph atlas drawn at its size. The textures of one draw are all nearest, or none is; mixing them is a panic.
- **Mipmaps.** A texture drawn smaller than it is, as the ground far away, has many of its pixels under each pixel of the picture; `sample` reads only four of them, so the picture flickers as it moves. `gpu.texture(width, height, pixels, mipmaps: true)` has the GPU make smaller copies of it, its **mipmaps**: each half as wide and high as the one before, down to 1 × 1, each pixel the average of the four under it, as linear colours. In a fragment fn, `sample` then reads the copy whose pixels are about the size of the picture's, blended with the next one, so a far texture shows the average of its pixels:

  ```kavach
  const ground = try gpu.texture(1024, 1024, grass, mipmaps: true)
  ```

  - The copies take a third more of the GPU's memory. Each layer (15.3) has its own.
  - The GPU makes them when the texture is made, and again after each `gpu.update` of it.
  - A texture with `nearest: true` reads the nearest pixel of the nearest copy.
  - On the CPU, `sample` reads the texture itself, never a copy: the CPU knows nothing of the size it is drawn at.
  - A compressed texture's mip levels, from its KTX2 file, are read the same way. A canvas's texture has none.
- **Changing part of a texture.** `gpu.update(t, x, y, width, height, pixels)` changes the pixels of texture `t` from pixel `x`, `y` (from the top left), `width` × `height` pixels, with `pixels` as many bytes a pixel as `t` has. `t` is an `inout` parameter (3.9): its pixels change on the GPU and in `t`, so `sample` on the CPU sees them too. On a texture with layers (15.3), it changes layer 0. A draw already sent keeps what it read. A part past the texture's edges, or another number of bytes, is a panic (a contract), and so is updating a texture only the GPU reads. A glyph atlas that grows (14.31) sends only its new rows:

```kavach
atlas = atlas.add(sans, typed)
if atlas.image.height > letters.height {
    letters = try gpu.texture(atlas.image.width, atlas.image.height, atlas.image.pixels)
} else {
    gpu.update(letters, 0, 0, atlas.image.width, atlas.image.height, atlas.image.pixels)
}
```

## 14.24.2 Present modes

By default a screen shows its frames at the screen's rate: `frame()` waits while the last picture isn't shown yet. So a loop of frames runs at 60 a second on a 60 Hz screen, and never draws a picture nobody sees. A game that measures its own speed, or a tool that wants its newest picture shown at once, chooses another mode where the screen is made:

```kavach
const screen = try gpu.screen(win, present: Present.Mailbox)
```

| `Present` | `frame()` and `show()` | Tearing | Where the GPU lacks it |
|---|---|---|---|
| `Present.Vsync` (the default) | `frame()` waits for the screen's refresh when the last picture isn't shown yet; every picture is shown, in order | None | Every GPU has it |
| `Present.Mailbox` | `frame()` doesn't wait: a picture shown replaces one still waiting for the refresh, which is never shown | None | `Vsync` |
| `Present.Immediate` | `frame()` doesn't wait: a picture shown goes to the screen at once, even in the middle of a refresh | One refresh may show the top of one picture and the bottom of the next | `Mailbox`, then `Vsync` |

- A mode the GPU lacks falls back as the table says, with no error. Which modes there are depends on the GPU, its driver and the window system, so a program asking for `Mailbox` runs everywhere, at the screen's rate where it must.
- A loop that doesn't wait draws as fast as the GPU can, and uses its power for pictures nobody sees. A user interface that draws only when something changed (`Redraw`, 14.22.1) keeps `Vsync`.
- A canvas has no present mode: its frames never wait (14.24.1).
- Under `kavach test`, a screen on a fake window (11.5) takes any mode and draws nowhere, as before. It takes any latency, and reports the mode it asked for and the format `"Bgra8UnormSrgb"`. It has no HDR: `screen.hdr` is `false`, as on a monitor that shows none.

**The mode and format a screen got.** `screen.present_mode` is the mode the screen got: the one asked for, or the one it fell back to. `screen.format` is the colour format of its pictures, as `wgpu` names it, the name `KAVACH_PAR_LOG` notes too (14.24.1). A screen takes an sRGB format where the GPU offers one, so the colours a program gives look as they should; `"Bgra8UnormSrgb"` on most systems. Both stay as they are while the screen lives, as the window changes size.

```kavach
const screen = try gpu.screen(win, present: Present.Mailbox)
if screen.present_mode != Present.Mailbox {
    print(`no mailbox here: {screen.present_mode}`)   // Vsync
}
```

**Frames waiting to be shown.** While the GPU draws one picture, the pictures before it may wait to be shown. `latency:` is how many may wait at most: 1 to 3, 2 when left out. With 1, a frame's picture is drawn only once the one before it is shown, so what the player does shows a refresh sooner, and the GPU sometimes waits. With 3, the GPU waits least, and a picture shows later. Another number is a panic (a contract).

```kavach
const screen = try gpu.screen(win, latency: 1)   // a fighting game: input shows soonest
```

- The system takes `latency` as the most it should keep waiting; some keep one picture more, and the window system may add its own. A screen doesn't read back what it got.
- A canvas has no latency: its frames are drawn when they are shown (14.24.1).

**HDR screens.** An ordinary screen shows colours up to white, 1.0. A monitor in HDR shows brighter ones: the sun, a spark, a lamp at night. `hdr: true` asks for a screen whose pictures keep colours past 1.0, and `screen.hdr` says whether it got one:

```kavach
const screen = try gpu.screen(win, hdr: true)
if not screen.hdr {
    print("no HDR on this monitor now: colours stop at white")
}
```

- An HDR screen's pictures are 16-bit floats, linear, in the colours of sRGB (called scRGB): `screen.format` is `"Rgba16Float"`. A fragment fn's colour of 1.0 is the white an ordinary screen shows, and 4.0 is four times as bright, as far as the monitor goes. So a picture drawn for an ordinary screen looks the same on an HDR one.
- Fitting a scene's colours to what the monitor shows (tone mapping) is the program's: a game draws its lit scene into a canvas of floats (14.24.1), then into the screen through a fragment fn of its own.
- A screen gets HDR only when the system shows the window's monitor in HDR now (on Windows, with **Use HDR** on in the display settings) and the GPU offers scRGB for the window. Anywhere else it falls back with no error to an ordinary screen: `screen.hdr` is `false`, and a colour past 1.0 shows as white. A program never turns a monitor's HDR on.
- Windows and macOS say whether a monitor is in HDR. Linux's window systems don't say yet, so a screen there gets no HDR.
- `screen.hdr` stays as it is while the screen lives, as `format` does. When the window moves to another monitor, or HDR is turned off meanwhile, the system shows the pictures as well as that monitor can; a new screen asks again.

## 14.24.3 Drawing without a usable GPU

Some machines have no GPU a program can draw with: a server or a CI machine, a virtual machine with no GPU passed to it, a remote desktop, a GPU whose driver fails. Most of them still have a **software GPU**: one that draws on the processor, reached through the same interfaces as a real one. Windows 10 and later have WARP, through DirectX 12. Linux has Mesa's llvmpipe (OpenGL) or lavapipe (Vulkan) where they are installed. macOS has none. `system.gpus()` lists it with the kind `GpuKind.Software` (14.25).

**Drawing falls back to it by itself.** When no other GPU opens, screens, canvases, textures and pipelines use a software GPU:

```kavach
use std.gpu

fn main() ! GpuError uses Window, Console {
    // On a machine with no GPU but WARP, this draws on the processor.
    const canvas = try gpu.canvas(64, 64)
    const frame = try canvas.frame()
    frame.clear(1.0, 0.0, 0.0)
    frame.show()
    print(canvas.pixels()[0])   // 255
}
```

- It draws by the same rules as any GPU (15.3). As between two hardware GPUs, a part of a colour drawn where triangles blend may differ by one step.
- It is slower: the processor draws every pixel. That suits a user interface or a test, and is too slow for most games.
- A screen on it shows in its window as any screen does, through the window system, so a remote desktop shows it too.
- GPU `map`s don't go to it: they run on the CPU, which runs Kavach's own code faster (15.6).
- With no software GPU either, drawing is `Unavailable`, saying `this machine has no GPU, not even a software one`. A machine that has GPUs, none of which can be used now, is told apart, as its GPUs may be only busy: when listing them takes over 10 seconds (15.6) it says `no GPU answered within 10 s: its driver may be busy or hung`, and when each listed one fails to open or is out of memory it names each with why: `no GPU could be opened now (NVIDIA GeForce RTX 4070: it ran out of memory)`.
- `KAVACH_PAR_LOG=1` notes the fall back: `kavach: drawing on GPU 2 (Microsoft Basic Render Driver), a software GPU: no other GPU opened`.

**Choosing it.** `KAVACH_GPU=software`, or `[run] gpu = "software"` in `kavach.toml` (15.6), makes the first software GPU the program's GPU even where a hardware one is there. Use it to see how a program runs on a machine without a GPU, or to draw the same pixels on every test machine. GPU `map`s go to it too, as to any device a setting names. On a machine with no software GPU, the program stops at its start, as for any device a setting names that isn't there.

**The low-power GPU.** Many laptops have two GPUs: the processor's own (integrated), which uses less power, and a discrete one, which is faster. Drawing uses the best by default (15.6): the discrete one. An app that doesn't need its speed, such as an editor or a chat program, saves the battery by asking for the other one:

```toml
[run]
gpu = "low-power"
```

`low-power` (or `KAVACH_GPU=low-power` for one run) makes the best integrated GPU the program's GPU, or leaves the system's choice on a machine with none. It is a setting of the program, not an argument of `gpu.screen`: a program's screens, canvases, textures and pipelines all live on one GPU, and a texture made on one GPU can't be drawn on another.

## 14.24.4 Pipelines kept between runs

*Not built yet; waits for a maintainer's review of [decision 0174](../../decisions/0174-gpu-pipeline-cache-on-disk.md).*

The GPU's driver turns each pipeline into the GPU's own machine code when it is made. A program's second start needn't do that again: the driver's **pipeline cache** is saved when the program ends and read when it opens the GPU. Nothing in the program changes:

```kavach
// shop.kav: the first start compiles this pipeline; the next one
// makes it from the cache saved in shop's cache folder.
const flat = gpu.pipeline(corner, paint)
```

- The file is in the program's cache folder, as `app.cache_dir(name)` gives it (14.30), with `name` the main file's name: `gpu/` and a name for the GPU in it, so each GPU keeps its own. The system may clear it; the next start compiles again.
- Only GPUs drawn through Vulkan have such a cache. On others, no file is read or written, and pipelines are compiled at each start, as before.
- A file that is damaged, cut short, or made by another GPU, another driver or another version of Kavach is not used: the program compiles its pipelines as on a first start, and saves a new file at its end.
- It is written only when it changed, and so that a program reading it never sees half a file. A file that can't be written is let go.
- Under `kavach test`, nothing is read or written.

## 14.24.5 What the GPU can do

GPUs differ in how much they can do: how big a texture may be, how many textures a fragment fn reads, how much a list on the GPU holds. `gpu.limits()` says it for the program's GPU that draws, and which GPU that is, so a program chooses what to draw before it draws:

```kavach
use std.gpu

fn shadow_size() -> Int ! GpuError uses Window {
    const l = try gpu.limits()
    if l.software {
        return 512        // a software GPU (14.24.3) draws on the processor
    }
    l.texture_size.min(4096)
}
```

| `GpuLimits` field | What it is |
|---|---|
| `device: Int` | The GPU that draws, by its number, as `gpu.devices()` lists them (15.6) |
| `software: Bool` | Whether it is a software GPU (14.24.3): drawing fell back to it, as no other GPU opened, or a setting chose it |
| `texture_size: Int` | The widest and highest texture it takes, in pixels |
| `textures: Int` | The most textures one fragment fn reads |
| `vertex_fields: Int` | The most fields a vertex and its instance have together (15.3) |
| `buffer_bytes: Int` | The most bytes one list on the GPU holds |
| `list_bytes: Int` | The most bytes of a list one `gpu fn` reads or writes at once |
| `shared_bytes: Int` | The most bytes of a draw's shared value |
| `texture_list: Int` | The most textures in a list a fragment fn reads (15.3): 0 on a GPU that reads no lists of textures |

- These are the GPU's own limits. Kavach's own rules still hold where they are smaller: a texture or canvas is at most 8192 pixels each way (14.24), and a vertex's fields are counted as 15.3 says.
- With no GPU, not even a software one, it is `Unavailable`, as drawing is (14.24.3).
- It opens the GPU that draws, as a canvas does, so it needs `Window` (14.24). Under `kavach test`, it is the real GPU's, as a canvas is.
- `gpu.devices()[l.device]` gives that GPU's name and kind; listing them needs `Gpu` (15.6).

## 14.24.6 A lost GPU

A GPU can stop working while a program draws: its driver is reset after a hang (a TDR on Windows), it is unplugged, or the system moves the program to another GPU, as a laptop switching GPUs does. Everything the program had in its memory is gone with it. The program doesn't crash or hang: its next frame says so, and it makes what it draws with again.

```kavach
fn run(win: AppWindow) ! GpuError uses Window {
    let screen = try gpu.screen(win)
    let atlas = try gpu.texture(64, 64, glyphs)    // `glyphs`: the program's own pixels
    const flat = gpu.pipeline(corner, paint)
    while true {
        const frame = match screen.frame() {
            ok(f) => f,
            err(GpuError.Lost(_)) => {
                screen = try gpu.screen(win)          // on the GPU opened again
                atlas = try gpu.texture(64, 64, glyphs)
                continue
            },
            err(e) => fail e,
        }
        frame.draw(flat, quads, textures: [atlas])  // `flat` needs nothing: compiled again
        frame.show()
    }
}
```

- **What gives `Lost`:** `frame()` of a screen or canvas made on the lost GPU, at once and every time after, and `canvas.pixels()` of one, which panics with the same reason, as it has no error to give.
- **Nothing crashes in between.** A frame had before the loss takes its draws and `show()` as usual, and none of it reaches the screen. `gpu.update` of a texture made on the lost GPU changes nothing.
- **Made again:** a screen, canvas or texture made after the loss is on the GPU opened again (15.6): the same one after a driver reset, or else the next one, as 15.6 ranks them. A new screen on a window lets go of the lost one's hold on it. Drawing with a texture made before the loss is a panic, saying to make it again.
- **Pipelines need nothing:** a pipeline is the program's shaders, not the GPU's, so it is compiled again for the new GPU at its next draw, as `KAVACH_PAR_LOG` notes (14.24.1). Making it again with `gpu.pipeline` gives the same pipeline.
- **The program keeps its source data:** pictures, meshes and other lists it draws, as a game keeps its textures' files. A list it holds is sent again from the CPU's copy; a list whose items were only in the lost GPU's memory can't be read (15.6).
- `KAVACH_PAR_LOG=1` notes the loss and the GPU opened again: `kavach: GPU 0 (NVIDIA GeForce RTX 4070) was lost, and opened again`.
- For tests, `KAVACH_FAKE_GPU_LOSS=n` loses the GPU as the program asks for its `n`th frame, counting the frames of every screen and canvas from 1, as a driver reset would.

## Open questions

- For a maintainer's review (14.24.1): a frame's clip, blending and mask are state the draws after them follow, not arguments of each draw, so `frame.draw` keeps its shape. The mask is one mark a pixel, not nested masks. A canvas needs `Window`, as `gpu.texture` does, though it opens no window. Pipelines' other forms are compiled at their first draw, not ahead.
- **For a maintainer's review** (14.24, 14.24.1, [decision 0216](../../decisions/0216-shaders-checked-at-build.md)): a refused shader is a build error, not a warning. The listed forms are the program's, not each pipeline's: any pipeline may be drawn after any `set_mask`, so each form is listed for all of them. The forms listed are not compiled ahead when the program runs, as a program with many pipelines and masks would then compile each pipeline in every form at its start. `naga` checks a shader for a GPU with none of `wgpu`'s optional features, as `std.gpu` opens one.
- Compiling pipelines when the program is built (`kavach build`), kept with it, so no shader compiles while a game runs (decision 0106's next stage). The machine code depends on the player's driver, so the driver's cache is kept after the first run instead (14.24.4). Every shader is checked at `kavach build` (14.24).
- **For a maintainer's review** ([decision 0174](../../decisions/0174-gpu-pipeline-cache-on-disk.md)): the pipeline cache in each program's own cache folder rather than one folder for every Kavach program, and the second `unsafe` call in `runtime/gpu` it needs.
- Changing part of a 16-bit texture, a `gpu.update` of `[UInt16]` (14.24.1).
- KTX2 files supercompressed with Basis Universal (ETC1S, UASTC), which a GPU of any kind can read once they are turned into its blocks. Zstandard is read (14.24).
- Changing part of a layer other than the first with `gpu.update`; cube maps and layers in KTX2 files.
- Reading image files into textures: left to packages, which give `gpu.texture` the pixels.
- HDR10 (a 10-bit format in BT.2020's colours, through the PQ curve) as an HDR screen's format: every system that says a monitor is in HDR offers scRGB (14.24.2), and HDR10 would make each program encode its colours itself.
- The brightest colour an HDR monitor shows, for tone mapping: `wgpu` reads it on Windows and macOS. A game's own brightness setting stands in for it until an engine needs it.
- **For a maintainer's review** (14.24.2, 2026-12-09): `hdr: true` on `gpu.screen` with `screen.hdr` saying what it got, not a list of formats; scRGB only, no HDR10; HDR only where the system says the monitor is in HDR now, so never on Linux yet; `screen.hdr` read once, when the screen is made; no `hdr` on `Monitor` (14.22.3), as a screen asking for it answers.
- A GPU's memory for budgets (14.24.5): `wgpu` doesn't report it, and reading it needs each system's own calls in `unsafe` code (15.6). Left out until an engine needs it.
- **For a maintainer's review** (14.24.2, 14.24.5): `screen.format` as `wgpu`'s name in a `String`, not a union of formats, as more come with HDR; `latency:` from 1 to 3, not read back; `gpu.limits()` needing `Window`, as the GPU that draws is opened, with six limits that drawing and `gpu fn`s meet today (no compute workgroup limits until `gpu.run` is built), and `software` and `device` saying what drawing fell back to.
- **For a maintainer's review** (14.24.6, 2026-12-09): pipelines are compiled again by themselves after a loss, so only screens, canvases and textures are made again; `canvas.pixels()` of a lost canvas panics, as it gives no error; a frame had before the loss takes its draws and shows nothing, rather than panicking; `gpu.update` of a lost texture changes nothing; the name `KAVACH_FAKE_GPU_LOSS` and its counting of frames.
- **For a maintainer's review** ([decision 0157](../../decisions/0157-drawing-without-a-usable-gpu.md)): `present:` on `gpu.screen` with `Vsync`, `Mailbox` and `Immediate`, falling back with no error; drawing falling back to a software GPU by itself, while `map`s go to the CPU; `software` and `low-power` as values of `KAVACH_GPU` and `[run] gpu`, `low-power` never missing; low power as a setting of the program, not of a screen.
- **For a maintainer's review** (2026-12-09, [decision 0215](../../decisions/0215-float-canvases-and-several-pictures.md)): `format:` is given to canvases only, not screens; the formats are named `Srgb8`, `Float16` and `Float11`; a canvas of floats is read back with `floats()`, not `pixels()`; several pictures are a canvas's frame with `also:`, at most 4 in all; a pipeline drawing several colours is compiled at its first draw.
- **For a maintainer's review** (2026-12-09): a canvas's depths are a `Texture`, not a type of their own, and a fragment fn's texture read with `sample_compare` is depths; on the CPU, `sample_compare` is a panic, as depths can't be read back; a spot past an edge compares with the edge's depth.
