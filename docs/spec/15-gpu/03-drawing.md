# 15.3 Drawing

A picture is drawn by two kinds of `gpu fn` ([decision 0106](../../decisions/0106-drawing-on-the-gpu.md)): a `gpu vertex fn` works out where each corner of a triangle goes on the screen, and a `gpu fragment fn` gives the color of each pixel inside it. `gpu.pipeline` puts the two together, and a frame draws with it (14.24).

```kavach
type Corner {
    x: Float32
    y: Float32
}

type Dot {
    x: Float32
    y: Float32
    heat: Float32
}

type Camera {
    zoom: Float32
}

type Lit {
    position: (Float32, Float32, Float32, Float32)
    heat: Float32
}

gpu vertex fn place(c: Corner, d: Dot, cam: Camera) -> Lit {
    Lit(position: ((c.x + d.x) * cam.zoom, (c.y + d.y) * cam.zoom, 0.0, 1.0), heat: d.heat)
}

gpu fragment fn glow(l: Lit) -> (Float32, Float32, Float32, Float32) {
    (l.heat, 0.2, 1.0 - l.heat, 1.0)
}

const dots = gpu.pipeline(place, glow)
frame.draw(dots, square, instances: swarm, shared: Camera(zoom: 1.0))
```

- Both follow the rules of a `gpu fn` (15.1), and are ordinary functions on the CPU too.
- A `gpu vertex fn` takes the vertex, then, if the draw has them, the instance and the value shared by the whole draw, in that order: one, two or three records. It gives a record whose field `position` is four `Float32`s, as a tuple or a `Vec4<Float32>` (14.28): where the corner lands, from -1 to 1 across the window (x right, y up), then depth and `w`, as GPUs take them. Its other fields, `Float32`s, go to the fragment fn, blended between the triangle's corners.
- A `gpu fragment fn` takes the vertex fn's result and gives the pixel's color: red, green, blue and opacity, each from 0 to 1, as four `Float32`s or a `Vec4<Float32>`; or several colours, for several pictures at once (below).
- The GPU blends that color over what the frame holds, by its opacity, plain or premultiplied (14.24.1). Like `/` and `sqrt` (15.2), blending may round differently from one GPU vendor to another: a blended part of a color may differ by one step (one in 255).
- **The shared value in the fragment fn.** A `gpu fragment fn` may take the value shared by the draw after its input, before any textures: a colour, a corner radius or a time every pixel reads. It is the same value the vertex fn takes last, of the same type; a vertex fn that doesn't read it need not take it, and the draw still gives it as `shared:`. A vertex fn and a fragment fn taking shared values of two types is a compile error.

```kavach
type Style {
    radius: Float32
    softness: Float32
}

gpu fragment fn rounded(s: Spot, style: Style) -> (Float32, Float32, Float32, Float32) {
    const d = corner_distance(s.u, s.v, style.radius)          // a gpu fn of the program's own
    const edge = math.fwidth(d) * style.softness
    (1.0, 1.0, 1.0, 1.0 - math.smoothstep(-edge, edge, d))   // soft by one pixel at any size
}

frame.draw(boxes, corners, instances: rects, shared: Style(radius: 6.0, softness: 1.0))
```

- **`math.fwidth(x)`** is how much `x` changes from this pixel to the next across, plus to the next down: the GPU works out neighbouring pixels together, and compares them. It is for edges one pixel soft at any scale, as text from a distance atlas (14.31) and rounded corners want. It works only in a `gpu fragment fn`; anywhere else it is a compile error. Every pixel must reach it, as WGSL requires: not inside an `if` or a loop that depends on the pixel. On the CPU, where no neighbours are drawn, it is 0, so an edge drawn there is sharp.
- `gpu.pipeline(v, f)` is a compile error unless `v` is a `gpu vertex fn`, `f` a `gpu fragment fn`, and `f` takes what `v` gives. `frame.draw` is a compile error unless its vertices, instances and shared value are what `v` takes.
- `vertex` and `fragment` are words only between `gpu` and `fn`.
- A vertex's, instance's or shared value's fields are `Float32`s, `Int32`s or `UInt32`s, 1 to 16 of them; a shared value may also hold lists (see *Lists read by index* below). A vertex and an instance have at most 16 fields between them, as a GPU reads at most 16 for each corner: a vertex of 2 fields leaves 14 for the instance, as a user interface's rectangle wants (place, size, colours, corner radii, clip). More is a compile error that says how many there are.
- A draw can't stop the program, so in a vertex or fragment fn a whole-number overflow or a division by zero gives a wrong value for that corner or pixel, not a panic (5.6): the GPU has no way to say so in the middle of a frame. On the CPU, the same fn panics as any other.

### Depth

A pipeline made with `depth: true` draws a pixel only where it is nearer than what is already there, so a 3D scene can be drawn in any order:

```kavach
const solid = gpu.pipeline(place, shade, depth: true)
frame.clear(0.0, 0.0, 0.0)
frame.draw(solid, far_wall)
frame.draw(solid, near_box)
```

- A pixel's depth is the third part of `position` divided by the fourth: 0 is nearest, 1 farthest. Only pixels from 0 to 1 are drawn.
- Each frame keeps one depth for each pixel. They start at 1, the farthest, and `frame.clear` sets them back to 1. A pixel drawn with depth keeps its depth there, and a later one is drawn only where its depth is less.
- A pipeline without depth (the default) neither looks at the depths nor changes them: it draws over what is there, as before.
- `depth:` is written `true` or `false`: it is part of the pipeline, which is compiled ahead (14.24). Any other value is a compile error.

### Textures

A `gpu fragment fn` can read pictures, `Texture`s, which it takes after its input. `t.sample(u, v)` gives the color of texture `t` at `u` (0 left, 1 right) and `v` (0 top, 1 bottom):

```kavach
type Spot {
    position: (Float32, Float32, Float32, Float32)
    u: Float32
    v: Float32
}

gpu fragment fn paint(s: Spot, skin: Texture) -> (Float32, Float32, Float32, Float32) {
    skin.sample(s.u, s.v)
}

const tiles = gpu.pipeline(place, paint)
const skin = try gpu.texture(2, 2, pixels: checkers)
frame.draw(tiles, square, textures: [skin])
```

- A color from `sample` is blended between the four pixels nearest the spot, red, green, blue and opacity, each from 0 to 1. A spot past an edge takes the edge's pixels, unless the texture was made with other `edges:` (below).
- A texture's colors are in sRGB, as image files and screens have them: a texture sampled and drawn as it is shows its own pixels.
- `frame.draw` gives one texture for each `Texture` the fragment fn takes, in order, as `textures:`. Leaving `textures:` out when the fragment fn takes one is a compile error; a list of another length is a panic.
- `sample`, `sample_dir` and `sample_compare` (below) are the calls on a `Texture` a `gpu fn` can make, and only a `gpu fragment fn` takes textures. On the CPU, `sample` reads the same pixels and gives the same colors, up to rounding, except for a texture with mipmaps drawn smaller than it is (14.24.1).

**Past the edges.** A floor or a wall shows one small picture many times over. `gpu.texture(…, edges: Edges.Repeat)` makes a texture whose `sample` past an edge reads the texture again, so `u` from 0 to 4 shows it four times across:

```kavach
const stone = try gpu.texture(64, 64, tile, edges: Edges.Repeat)
frame.draw(floor, ground, textures: [stone])   // its vertices give u and v from 0 to 8
```

| `Edges` | A spot past an edge reads | `sample(1.25, v)` reads as |
|---|---|---|
| `Edges.Clamp` (the default) | the edge's pixels | `sample(1.0, v)` |
| `Edges.Repeat` | the texture again, from its other side | `sample(0.25, v)` |
| `Edges.Mirror` | the texture again, mirrored at each edge, so no seam shows where two meet | `sample(0.75, v)` |

- The blending between the four nearest pixels follows the edges too: with `Repeat`, a spot near the left edge blends the first column with the last one, as the GPU does.
- `edges:` is given to `gpu.texture` and `gpu.compressed_texture`. A canvas's texture (14.24.1) takes the edge's pixels.
- The textures of one draw share their edges, as they share `nearest` (14.24.1): textures of two kinds of edges in one draw is a panic.
- `texture.edges` is what it was made with.

### Layers and cube maps

A texture can hold several pictures of one size, its **layers**: the frames of an animation, the ground's kinds of soil, the six faces of a sky. `gpu.texture(width, height, pixels, layers: n)` takes the `n` pictures one after another in `pixels`. `t.sample(u, v, layer)` reads layer `layer`, an `Int32`; `t.sample(u, v)` reads layer 0:

```kavach
type Spot {
    position: (Float32, Float32, Float32, Float32)
    u: Float32
    v: Float32
    soil: Float32
}

gpu fragment fn ground(s: Spot, soils: Texture) -> (Float32, Float32, Float32, Float32) {
    soils.sample(s.u, s.v, Int32(s.soil))
}

const soils = try gpu.texture(64, 64, grass + sand + rock, layers: 3)
```

- A layer below 0 reads layer 0, and one past the last reads the last, on the GPU and on the CPU alike. Layers are never blended with each other.
- `layers:` is 1 to 256. `pixels` then has `width * height * 4 * layers` bytes, or `width * height * layers` for one channel; another length is a panic (a contract).

A texture of 6 square layers is also a **cube map**: the faces of a cube seen from its middle, for a sky or the reflections around a shiny thing. `t.sample_dir(x, y, z)` gives its colour in direction `(x, y, z)` from the middle: the face the direction meets, at the spot where it meets it. Only the direction counts, not its length.

```kavach
gpu fragment fn sky(s: Look, faces: Texture) -> (Float32, Float32, Float32, Float32) {
    faces.sample_dir(s.x, s.y, s.z)
}

const faces = try gpu.texture(512, 512, right + left + top + bottom + front + back, layers: 6)
```

The layers are the faces in this order, as GPUs keep them. The face is the one of the direction's largest part; `u` and `v` on it grow toward the parts the table names, `m` being the largest part's size:

| Layer | Face | `u` | `v` |
|---|---|---|---|
| 0 | `+x` | `(1 - z / m) / 2` | `(1 - y / m) / 2` |
| 1 | `-x` | `(1 + z / m) / 2` | `(1 - y / m) / 2` |
| 2 | `+y` | `(1 + x / m) / 2` | `(1 + z / m) / 2` |
| 3 | `-y` | `(1 + x / m) / 2` | `(1 - z / m) / 2` |
| 4 | `+z` | `(1 + x / m) / 2` | `(1 - y / m) / 2` |
| 5 | `-z` | `(1 - x / m) / 2` | `(1 - y / m) / 2` |

- `sample_dir` on a texture that isn't 6 square layers is a panic (a contract): on the CPU at the call, on the GPU at the draw. The direction `(0, 0, 0)` reads as `(1, 0, 0)`.
- Near a face's edge, the GPU blends the pixels of the two faces that meet there, so a sky shows no seam; the CPU takes the edge pixels of the one face. Away from the edges they give the same colours, up to rounding. Where two parts are equally large, the CPU takes `z`'s face before `y`'s, and `y`'s before `x`'s. **(For a maintainer's review, 2026-12-09.)**
- In a fragment fn, a cube map read by `sample(u, v, layer)` too reads that face, as on the CPU.
- A canvas's texture and a compressed texture have one layer and no cube: a fragment fn that reads them by layer or by direction is a panic at the draw. **(For a maintainer's review, 2026-12-09.)**

### Lines and points

A pipeline draws triangles, or, made with `shape:`, lines or points: a chart's axes, a wireframe, a star field.

```kavach
const axes = gpu.pipeline(place, ink, shape: Shape.Lines)
frame.draw(axes, [Corner(x: -1.0, y: 0.0), Corner(x: 1.0, y: 0.0)])   // one line across
```

| `Shape` | The vertices make | With `indices:` |
|---|---|---|
| `Shape.Triangles` (the default) | a triangle of each three | each three indices a triangle |
| `Shape.Lines` | a line of each two, one pixel wide | each two indices a line |
| `Shape.Points` | a point of each one, one pixel | each index a point |

- A line or a point is drawn by the same rules as a triangle: the fragment fn colours each of its pixels, and depth, blending, the clip and the mask apply to it.
- Vertices left over at the end (one, for lines) draw nothing, as for triangles.
- A line is one pixel wide and a point one pixel, on every GPU: a wider line or a bigger point is two triangles (a quad) the program draws itself.
- `shape:` is written `Shape.Triangles`, `Shape.Lines` or `Shape.Points`: it is part of the pipeline, compiled ahead (14.24), as `depth:` is. Any other value is a compile error.

### Blending

A pipeline blends its colours over what the frame holds, by their opacity. Made with `blend:`, it adds them instead, for light, fire and glows, or multiplies, for shadows and tints:

```kavach
const glow = gpu.pipeline(place, spark, blend: Blend.Add)
```

| `Blend` | Each pixel's red, green and blue become | Use |
|---|---|---|
| `Blend.Over` (the default) | the colour over what is there, by its opacity: `c × a + d × (1 − a)` | most drawing |
| `Blend.Add` | what is there plus the colour by its opacity: `d + c × a` | light, glows, sparks: never darker |
| `Blend.Multiply` | what is there times the colour, by its opacity: `d × (c × a + 1 − a)` | shadows, tints: never lighter |

- `c` and `a` are the fragment fn's colour and opacity, `d` the colour there. Blending is in linear light, as for `Over` (14.24), and a part above 1 is 1.
- After `frame.set_premultiplied(true)` (14.24.1) the colour is already multiplied by its opacity, in every mode: `Add` gives `d + c`, and `Multiply` gives `d × (c + 1 − a)`.
- The opacity the picture keeps is as for `Over` in every mode: `a + e × (1 − a)`, `e` the opacity there.
- `blend:` is written `Blend.Over`, `Blend.Add` or `Blend.Multiply`, as `shape:` is. No other ways of blending are given: a program that needs one draws into a canvas and reads it as a texture (14.24.1).
- **For a maintainer's review** (2026-12-09): `shape:` and `blend:` are fixed for each pipeline, as `depth:` is, not frame state like `set_premultiplied`; lines and points are one pixel; the opacity kept is `Over`'s in every mode; the textures of one draw share their edges.

### Lists read by index

A draw's shared value may hold lists, which its vertex fn and fragment fn read by index: the bones of a skinned mesh, a scene's lights, a palette. They don't go through each corner, so they don't count toward its 16 fields.

```kavach
type Light {
    x: Float32
    y: Float32
    power: Float32
}

type World {
    time: Float32
    lights: [Light]
}

gpu fragment fn lit(s: Spot, w: World) -> (Float32, Float32, Float32, Float32) {
    let sum: Float32 = 0.0
    for i in 0..w.lights.len() {
        sum += shine(s, w.lights[i])        // a gpu fn of the program's own
    }
    (sum, sum, sum, 1.0)
}

lights[3] = Light(x: 1.0, y: 2.0, power: 5.0)   // only this item goes over (15.7)
frame.draw(scene, ground, shared: World(time: t, lights: lights))
```

- A field of a shared value may be a list of `Float32`s, `Int32`s, `UInt32`s or `Bool`s, or of records or tuples of 1 to 16 of them. A shared value has at most 6 lists, and at most 16 other fields; it may be lists alone.
- A vertex or fragment fn only reads them, through the value it takes: `w.lights[i]` and `w.lights.len()`, whose key and length are `Int32`s, as in a kernel (15.7). Setting an item, or using the list another way, is a compile error that says why.
- The lists stay on the GPU as a draw's vertices do (15.7): a list the draw used stays there while the program holds it, a draw of an unchanged one sends nothing, and setting an item sends only that item.
- An index out of range gives the item's zero value (every field 0, or `false`) for that corner or pixel, not a panic, as an overflow does in a draw. On the CPU the same fn panics, as any index does.
- **For a maintainer's review** (2026-12-09): the lists come in the shared value, the smallest change: `frame.draw` and `Pipeline` stay as they are, and both fns see the same lists. The alternative was lists as parameters of their own after the fn's inputs, given as `frame.draw(…, lists: (bones, lights))`, which adds a fifth type to `Pipeline` and a rule for which fn takes which list. A `std.vec` vector or matrix as an item (bones as `Mat4`s) comes later: today a bone is a record of 16 `Float32`s.

### Several colours at once

A `gpu fragment fn` may give a record of 2 to 4 colours instead of one, each four `Float32`s or a `Vec4<Float32>`. A frame drawing into several pictures at once (14.24.1) puts the first field into its first picture, the second into the next, and so on:

```kavach
type Surface {
    color: (Float32, Float32, Float32, Float32)
    normal: (Float32, Float32, Float32, Float32)
}

gpu fragment fn surface(s: Spot) -> Surface {
    Surface(color: (s.r, s.g, s.b, 1.0), normal: (s.nx, s.ny, s.nz, 1.0))
}

const surfaces = gpu.pipeline(place, surface)
frame.draw(surfaces, mesh)   // a frame of a canvas `also:` one more
```

- Each colour is blended into its picture by its own opacity, as the pipeline's `blend:` says.
- With `Mask.Write` (14.24.1), the first colour's opacity says which pixels are marked.
- A record of one field, of more than 4, or with a field that isn't four `Float32`s, is a compile error.
- On the CPU the fn gives the record, as any fn does.

### Shadow maps

A canvas keeps its depths (Depth, above), and `canvas.depths()` gives them as a texture (14.24.1). A fragment fn compares a depth with them: `t.sample_compare(u, v, depth)` gives 1 where `depth` is as near as the depth kept at `u`, `v` or nearer, and 0 where it is farther. That is a shadow map: draw the scene from the light into a canvas, with depth; then, drawing it from the camera, compare each pixel's depth seen from the light with the canvas's. Where something nearer the light was drawn, the pixel is in its shadow:

```kavach
gpu fragment fn lit(s: Seen, shadow: Texture) -> (Float32, Float32, Float32, Float32) {
    // A little nearer than it is, so a surface doesn't shadow itself.
    const light = shadow.sample_compare(s.light_u, s.light_v, s.light_depth - 0.005)
    (s.r * light, s.g * light, s.b * light, 1.0)
}

const from_light = try gpu.canvas(1024, 1024)
// … the scene drawn into from_light through a pipeline made with depth: true
frame.draw(scene, mesh, textures: [from_light.depths()])
```

- Like `sample`, `sample_compare` blends between the four depths nearest the spot: each compared gives 1 or 0, and the answer is their blend, so a shadow's edge is soft by one pixel of the map. A spot past an edge compares with the edge's depths.
- A fragment fn's `Texture` read with `sample_compare` takes a canvas's depths, and one read with `sample` a picture. Reading one both ways is a compile error. A draw giving depths for a texture not read with `sample_compare`, or a picture for one that is, is a panic.
- A canvas's depths are 1, the farthest, until a frame draws them; a frame shown with no draw of depth since its start or its last `clear` leaves them all at 1, as 15.3 says a frame's depths start.
- Depths are kept in 24 bits, so two depths closer than about one part in 16 million compare as equal.
- Only the GPU reads depths: on the CPU, `sample_compare` is a panic (a contract).

### A list of textures

A fragment fn may take a list of textures, `[Texture]`, after its single ones, and pick one by index for each pixel: the materials of many things drawn in one draw, each instance naming its own.

```kavach
type Spot {
    position: (Float32, Float32, Float32, Float32)
    u: Float32
    v: Float32
    material: Float32
}

gpu fragment fn paint(s: Spot, materials: [Texture]) -> (Float32, Float32, Float32, Float32) {
    materials[Int32(s.material)].sample(s.u, s.v)
}

frame.draw(props, quad, instances: crates, textures: [wood, metal, rust])
```

- The list is the fragment fn's last parameter. A draw's `textures:` gives the single textures first, in order, then the list's, as many as it gives after them: at least one. Fewer is a panic.
- A fragment fn reads the list only as `xs[i].sample(u, v)`, which reads a texture's first layer, and `xs.len()`; the index and the length are `Int32`s, as for a shared value's lists. Anything else (a layer, `sample_dir`, `sample_compare`, the list or an item on its own) is a compile error that says so.
- An index out of range gives the colour 0, all four parts, not a panic, as an item out of range does in a draw. On the CPU the same fn panics, as any index does.
- The list's textures are pictures, not a canvas's depths, and share their sampling (`nearest:`, `edges:`) with the draw's other textures, as every texture of a draw does (14.24.1).
- Not every GPU reads a list of textures. `gpu.limits().texture_list` (14.24.5) is the most a list holds on the GPU that draws, and 0 on one that reads none (OpenGL and some older GPUs). A draw with a longer list, or with any list on such a GPU, is a panic.
- A pipeline whose fragment fn takes a list is compiled at its first draw with each length of list, as one giving several colours is (14.24.1): draw it once with each length while the program loads.
- **For a maintainer's review** (2026-12-09): a list as the fragment fn's last parameter, given through `textures:`, so `Pipeline` and `frame.draw` keep their shape; the pipeline compiled for each length of list rather than for the GPU's largest; an index out of range giving the colour 0; each pixel finding its texture by a step for each texture of the list, as software GPUs read no index that differs between pixels, so a list of hundreds costs each pixel hundreds of steps.
