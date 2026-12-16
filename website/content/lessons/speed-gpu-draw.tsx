import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

const DRAW = "15-gpu/03-drawing.md";
const TESTS = "tests/conformance/15-gpu";

// ---------- GPU › Drawing triangles ----------
//
// Spec 15.3. A drawing program opens a window, so this site shows the
// spec's example and doesn't run it; the same gpu fns are run on the
// CPU instead, and the compile errors are checked.

export const gpuDrawDoc: LessonDoc = {
  lead: "A gpu vertex fn places each corner of a triangle, a gpu fragment fn colors each pixel inside it, and gpu.pipeline joins the two for frame.draw, with depth for 3D, textures for pictures, lines and points, and ways of blending.",
  simple: <>A picture on a screen is made of many small triangles. For each corner, the GPU asks one function where it goes. For each pixel inside, it asks another what color it is. You write both functions in Kavach, and the GPU runs them for millions of pixels at once.</>,
  minutes: 9,
  before: ["speed/gpu/gpu-fn", "standard-library/gpu-screens"],
  body: (
    <>
      <P>
        This is the spec&apos;s example: dots of a swarm, each drawn as a square, under a camera. It draws into a
        window, so it is shown here, not run:
      </P>
      <SpecCode file="15-gpu/03-drawing.md" number="15.3" text={"gpu vertex fn"} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          A <C>gpu vertex fn</C> takes the vertex, then the instance and the value shared by the whole draw, if the
          draw has them, in that order. It gives a record whose <C>position</C> is where the corner lands: x and y from
          -1 to 1 across the window, then depth and <C>w</C>, as four <C>Float32</C>s or a{" "}
          <Link href="/docs/standard-library/vectors/">Vec4&lt;Float32&gt;</Link>.
        </li>
        <li>Its other fields, at most 8 and each a <C>Float32</C>, go to the fragment fn, blended between the triangle&apos;s corners.</li>
        <li>A <C>gpu fragment fn</C> gives the pixel&apos;s color: red, green, blue and opacity, each from 0 to 1, as four <C>Float32</C>s or a <C>Vec4&lt;Float32&gt;</C>.</li>
        <li>
          The GPU blends that color over what the frame holds, by its opacity. Blending may round differently from one
          GPU vendor to another, so a blended part of a color may differ by one step in 255.{" "}
          <SrcRef file="docs/spec/15-gpu/03-drawing.md" line={41} symbol="one step (one in 255)" label="spec 15.3 · blending" />{" "}
          <SrcRef file="tests/conformance/14-standard-library/gpu-premultiplied-blending.kav" label="within one step, tested" />
        </li>
        <li>
          <C>frame.draw(dots, square, instances: swarm, shared: camera)</C> draws the square once for each dot. A
          draw paints over what the frame already holds.
        </li>
        <li>
          Each three vertices make a triangle. <C>indices:</C> names them by their place instead, so triangles share
          corners: see <Link href="/docs/standard-library/gpu-screens/">GPU Screens</Link>.
        </li>
        <li>A vertex, an instance or a shared value is a record of 1 to 16 fields, each a <C>Float32</C>, <C>Int32</C> or <C>UInt32</C>. A vertex and an instance have at most 16 between them, as a GPU reads at most 16 for each corner: a vertex of 2 leaves 14 for the instance.</li>
        <li>
          A list a GPU <Link href="/docs/speed/gpu/map-on-the-gpu/">map</Link> made, still in GPU memory, is drawn from
          there with nothing copied, as vertices or instances. A swarm moved by a <C>map</C> each frame is drawn where it
          is, and never comes back to the CPU.
        </li>
        <li>
          A list a draw used stays in GPU memory while the program holds it. Drawn again unchanged, it sends nothing,
          and its indices aren&apos;t checked again: a mesh is sent at its first draw only. Setting some of its items,{" "}
          <C>ground[3] = c</C>, sends only those. With <C>KAVACH_PAR_LOG=1</C>, each list a draw sends is noted.{" "}
          <SrcRef file="tools/cli/tests/gpu_kept.rs" line={174} symbol="an_unchanged_list_is_drawn_without_sending_it" label="tested" />
        </li>
      </ul>
      <H2>A value every pixel reads</H2>
      <P>
        A <C>gpu fragment fn</C> may take the value shared by the draw too, after its input and before any textures: a
        colour, a corner radius or a time that every pixel reads. Here each box&apos;s corners are rounded by the
        draw&apos;s one <C>Style</C>. Shown, not run:
      </P>
      <SpecCode file="15-gpu/03-drawing.md" number="15.3" text={"gpu fragment fn rounded"} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It is the same value the vertex fn takes last, of the same type. A vertex fn that doesn&apos;t read it need not take it, and the draw still gives it as <C>shared:</C>.</li>
        <li>A vertex fn and a fragment fn taking shared values of two types is a compile error.</li>
      </ul>
      <SrcRef file="tests/conformance/15-gpu/gpu-fragment-fn-reads-the-shared-value.kav" label="the fragment fn's shared value, tested" />
      <H2>The same fns on the CPU</H2>
      <P>
        A vertex or fragment fn is an ordinary function on the CPU too. So you can call it with one corner and see
        what the GPU would get, in a test or a <C>print</C>, with no window:
      </P>
      <Ex name="gpu/draw-on-cpu" />
      <H2>Depth: the nearest pixel wins</H2>
      <P>
        A pipeline made with <C>depth: true</C> draws a pixel only where it is nearer than what is already there. So a
        3D scene can be drawn in any order, and a near box still hides the wall behind it. Shown, not run:
      </P>
      <SpecCode file="15-gpu/03-drawing.md" number="15.3" text={"depth: true"} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A pixel&apos;s depth is the third part of <C>position</C> divided by the fourth: 0 is nearest, 1 farthest. Only pixels from 0 to 1 are drawn.</li>
        <li>Each frame keeps one depth for each pixel. They start at 1, the farthest, and <C>frame.clear</C> sets them back to 1.</li>
        <li>A pipeline without depth, the default, neither looks at the depths nor changes them: it draws over what is there.</li>
      </ul>
      <P>
        <C>depth:</C> is part of the pipeline, which is compiled before it draws. So it is written <C>true</C> or{" "}
        <C>false</C>, never a value worked out while the program runs:
      </P>
      <Ex name="gpu/depth-written.fails" />
      <H2>Textures: drawing pictures</H2>
      <P>
        A <C>gpu fragment fn</C> can read pictures, <C>Texture</C>s, which it takes after its input.{" "}
        <C>t.sample(u, v)</C> gives the color of texture <C>t</C> at <C>u</C> (0 left, 1 right) and <C>v</C> (0 top, 1
        bottom). Shown, not run:
      </P>
      <SpecCode file="15-gpu/03-drawing.md" number="15.3" text={"fn paint("} />
      <P>
        <C>gpu.texture(width, height, pixels)</C> makes a texture from its pixels, four numbers each: red, green, blue
        and opacity, row by row from the top. <C>sample</C> works on the CPU too, with the same colors, so this runs
        with no window:
      </P>
      <Ex name="gpu/texture-sample" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A color from <C>sample</C> is blended between the four pixels nearest the spot. A spot past an edge takes the edge&apos;s pixels, unless the texture was made with other <Link href="/docs/speed/gpu/textures/">edges</Link>.</li>
        <li>A texture&apos;s colors are in sRGB, as image files and screens have them, so a texture drawn as it is shows its own pixels.</li>
        <li>A texture is 1 to 8192 pixels wide and high. Making one needs a GPU: with none, <C>gpu.texture</C> fails with a <C>GpuError</C>.</li>
        <li><C>sample</C>, <C>sample_dir</C> and <C>sample_compare</C> are the calls on a <C>Texture</C> a <C>gpu fn</C> can make, and only a <C>gpu fragment fn</C> takes textures. Edges, layers, cube maps and shadow maps are on <Link href="/docs/speed/gpu/textures/">Textures</Link>.</li>
      </ul>
      <P>
        <C>frame.draw</C> gives one texture for each <C>Texture</C> the fragment fn takes, in order, as{" "}
        <C>textures:</C>. Leaving it out is a compile error; a list of another length is a panic:
      </P>
      <Ex name="gpu/draw-no-textures.fails" />
      <H2>Compressed textures</H2>
      <P>
        <C>gpu.compressed_texture(file)</C> makes a texture from a KTX2 file&apos;s bytes. The GPU reads its compressed
        blocks as they are, so it takes 4 to 8 times less of the GPU&apos;s memory than <C>gpu.texture</C>&apos;s
        pixels: what big game pictures need.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The blocks are BC1 to BC7, which desktop GPUs read, or ASTC 4×4, which phones read. Width and height are each a multiple of 4.</li>
        <li>Its mip levels, the smaller copies for far away, come with it. It takes <C>edges:</C> as <C>gpu.texture</C> does.</li>
        <li>A file may be supercompressed with Zstandard, to be smaller on disk: each mip level is decompressed, through <Link href="/docs/standard-library/compression/">std.compress</Link>&apos;s zstd, before the GPU gets it. One supercompressed with Basis Universal is <C>BadTexture</C> for now.</li>
        <li>A GPU that can&apos;t read its blocks gives <C>Unavailable</C>.</li>
        <li>Only the GPU reads it, so <C>sample</C> on the CPU is a panic.</li>
        <li><C>texture.width</C> and <C>texture.height</C> give any texture&apos;s size in pixels.</li>
      </ul>
      <P>Bytes that aren&apos;t a KTX2 file are <C>BadTexture</C>, on any machine:</P>
      <Ex name="gpu/bad-ktx2" />
      <H2>Lines and points</H2>
      <P>
        A pipeline draws triangles, or, made with <C>shape:</C>, lines or points: a chart&apos;s axes, a wireframe, a
        star field. Here a line across a 4 × 4 canvas, then two points, each on one pixel&apos;s middle:
      </P>
      <Ex name="gpu/lines-points" />
      <ModuleTable file={DRAW} number="15.3" first="`Shape`" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A line or a point follows the same rules as a triangle: the fragment fn colours each pixel, and depth, blending, the clip and the mask apply.</li>
        <li>A line is one pixel wide and a point one pixel, on every GPU. A wider line or a bigger point is two triangles the program draws itself.</li>
        <li><C>shape:</C> is part of the pipeline, compiled ahead, as <C>depth:</C> is: it is written <C>Shape.Lines</C> and so on, never a value worked out while running.</li>
      </ul>
      <H2>Blending</H2>
      <P>
        A pipeline blends its colours over what the frame holds, by their opacity. Made with <C>blend:</C>, it adds
        them instead, for light, fire and glows, or multiplies them, for shadows and tints. Here 0.5 gray is drawn over
        0.25 gray each way, into a <Link href="/docs/standard-library/gpu-screens/drawing-for-user-interfaces/#canvases-of-floats">canvas of floats</Link>:
      </P>
      <Ex name="gpu/blend" />
      <ModuleTable file={DRAW} number="15.3" first="`Blend`" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>c</C> and <C>a</C> are the fragment fn&apos;s colour and opacity, <C>d</C> the colour there. Blending is in linear light, and in a canvas of bytes a part above 1 is 1.</li>
        <li>After <C>frame.set_premultiplied(true)</C> the colour is already multiplied by its opacity: <C>Add</C> gives <C>d + c</C>, and <C>Multiply</C> gives <C>d × (c + 1 − a)</C>.</li>
        <li>The opacity a picture keeps is as for <C>Over</C> in every mode.</li>
        <li><C>blend:</C> is written by name, as <C>shape:</C> is. A program that needs another way draws into a canvas and reads it as a texture.</li>
      </ul>
      <H2>Lists read by index</H2>
      <P>
        A draw&apos;s shared value may hold lists, which its vertex fn and fragment fn read by index: the bones of a
        skinned mesh, a scene&apos;s lights, a palette. They don&apos;t go through each corner, so they don&apos;t count
        toward its 16 fields. Here every pixel adds up the lights:
      </P>
      <Ex name="gpu/shared-lists" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A list holds <C>Float32</C>s, <C>Int32</C>s, <C>UInt32</C>s or <C>Bool</C>s, or records or tuples of 1 to 16 of them. A shared value has at most 6 lists and at most 16 other fields; it may be lists alone.</li>
        <li>A vertex or fragment fn only reads them: <C>w.lights[i]</C> and <C>w.lights.len()</C>, whose key and length are <C>Int32</C>s. Setting an item there is a compile error.</li>
        <li>The lists stay on the GPU as a draw&apos;s vertices do: an unchanged one sends nothing, and <C>lights[2] = …</C> sends only that item.</li>
        <li>An index out of range gives the item&apos;s zero value for that corner or pixel, not a panic, as an overflow does in a draw. On the CPU the same fn panics.</li>
      </ul>
      <H2>Several colours at once</H2>
      <P>
        A <C>gpu fragment fn</C> may give a record of 2 to 4 colours instead of one, each four <C>Float32</C>s or a{" "}
        <C>Vec4&lt;Float32&gt;</C>. A frame drawing into{" "}
        <Link href="/docs/standard-library/gpu-screens/drawing-for-user-interfaces/#several-pictures-at-once">several pictures at once</Link>{" "}
        puts the first field into its first picture, the second into the next, and so on.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each colour is blended into its picture by its own opacity, as the pipeline&apos;s <C>blend:</C> says.</li>
        <li>With <C>Mask.Write</C>, the first colour&apos;s opacity says which pixels are marked.</li>
        <li>A record of one field, of more than 4, or with a field that isn&apos;t a colour, is a compile error. On the CPU the fn gives the record, as any fn does.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${DRAW}`} line={172} label="spec 15.3 · lines, blending, lists, colours" />
        <SrcRef file="stdlib/gpu/modes.kav" line={28} symbol="Shape" />
        <SrcRef file="stdlib/gpu/modes.kav" line={32} symbol="Blend" />
        <SrcRef file={`${TESTS}/gpu-pipeline-draws-lines-and-points.kav`} label="lines and points, tested" />
        <SrcRef file={`${TESTS}/gpu-blend-adds-and-multiplies.kav`} label="blending, tested" />
        <SrcRef file={`${TESTS}/gpu-draw-reads-shared-lists-by-index.kav`} label="lists by index, tested" />
        <SrcRef file={`${TESTS}/gpu-draw-only-reads-shared-lists.kav`} label="only read, tested" />
        <SrcRef file={`${TESTS}/gpu-fragment-fn-gives-several-colours.kav`} label="several colours, tested" />
      </div>
      <H2>Mistakes caught when compiling</H2>
      <P>
        Every part of a draw is checked before the program runs. A vertex fn must give a <C>position</C>:
      </P>
      <Ex name="gpu/draw-no-position.fails" />
      <P><C>gpu.pipeline</C> takes a <C>gpu vertex fn</C> and a <C>gpu fragment fn</C>, not plain functions:</P>
      <Ex name="gpu/draw-plain-fn.fails" />
      <P>
        A draw gives what the vertex fn takes. Here <C>place</C> takes a <C>Camera</C> as its second parameter, so the
        draw must give it as <C>instances:</C>:
      </P>
      <Ex name="gpu/draw-no-instances.fails" />
      <Note>
        A draw can&apos;t stop the program halfway through a frame. So in a vertex or fragment fn, an overflow or a
        division by zero gives a wrong value for that corner or pixel, not a panic. On the CPU, the same fn panics as
        any other.
      </Note>
      <P>
        A pipeline is compiled for the GPU when it is made, or when a screen opens. Some forms are compiled at their
        first draw, and that frame waits: premultiplied blending, a mask, several colours at once, and a fragment fn
        with a list of textures. Draw those once while the program loads.
        The window, the screen and the frame are on{" "}
        <Link href="/docs/standard-library/gpu-screens/">GPU Screens</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/15-gpu/03-drawing.md" label="spec 15.3 · drawing" />
        <SrcRef file="docs/spec/14-standard-library/24-gpu.md" label="spec 14.24 · std.gpu" />
        <SrcRef file="tests/conformance/15-gpu/gpu-vertex-and-fragment-fns-run-on-the-cpu.kav" label="on the CPU, tested" />
        <SrcRef file="compiler/backend/wgsl/src/tests.rs" symbol="a_pipeline_draws_what_its_gpu_fns_say" line={312} label="real pixels, tested" />
        <SrcRef file="compiler/backend/wgsl/src/tests.rs" symbol="a_pipeline_compiles_before_its_first_draw" line={335} label="compiled before a draw, tested" />
        <SrcRef file="compiler/passes/src/gpu_stay/tests.rs" symbol="a_list_drawn_is_not_fetched" line={109} label="drawn in place, tested" />
        <SrcRef file="docs/decisions/0106-drawing-on-the-gpu.md" label="decision 0106" />
        <SrcRef file="tests/conformance/15-gpu/gpu-pipeline-depth-is-true-or-false.kav" label="depth, tested" />
        <SrcRef file="tests/conformance/15-gpu/gpu-fragment-fn-takes-textures-after-its-input.kav" label="textures, tested" />
        <SrcRef file="tests/conformance/15-gpu/frame-draw-gives-the-textures-its-fragment-fn-reads.kav" label="textures: given, tested" />
        <SrcRef file="tests/conformance/15-gpu/gpu-fn-reads-a-texture-only-by-sample.kav" label="only sample, tested" />
        <SrcRef file="tests/conformance/14-standard-library/a-bad-ktx2-file-is-bad-texture.kav" label="BadTexture, tested" />
        <SrcRef file="runtime/gpu/src/ktx2.rs" line={139} symbol="fn unpack" label="Zstandard levels" />
        <SrcRef file="runtime/gpu/src/ktx2.rs" line={201} symbol="fn a_zstd_supercompressed_file_is_decompressed" label="Zstandard, tested" />
        <SrcRef file="tests/conformance/14-standard-library/a-basis-ktx2-file-is-bad-texture.kav" label="Basis Universal, tested" />
        <SrcRef file="tools/cli/tests/textures.rs" symbol="a_texture_samples_on_the_cpu_as_on_the_gpu" label="sampled on the CPU, tested" />
      </div>
    </>
  ),
};
