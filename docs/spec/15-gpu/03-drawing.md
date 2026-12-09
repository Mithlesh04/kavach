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
- A `gpu fragment fn` takes the vertex fn's result and gives the pixel's color: red, green, blue and opacity, each from 0 to 1, as four `Float32`s or a `Vec4<Float32>`.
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
- A vertex's, instance's or shared value's fields are `Float32`s, `Int32`s or `UInt32`s, 1 to 16 of them. A vertex and an instance have at most 16 fields between them, as a GPU reads at most 16 for each corner: a vertex of 2 fields leaves 14 for the instance, as a user interface's rectangle wants (place, size, colours, corner radii, clip). More is a compile error that says how many there are.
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

- A color from `sample` is blended between the four pixels nearest the spot, red, green, blue and opacity, each from 0 to 1. A spot past an edge takes the edge's pixels.
- A texture's colors are in sRGB, as image files and screens have them: a texture sampled and drawn as it is shows its own pixels.
- `frame.draw` gives one texture for each `Texture` the fragment fn takes, in order, as `textures:`. Leaving `textures:` out when the fragment fn takes one is a compile error; a list of another length is a panic.
- `sample` is the one call on a `Texture` a `gpu fn` can make, and only a `gpu fragment fn` takes textures. On the CPU, `sample` reads the same pixels and gives the same colors, up to rounding.
