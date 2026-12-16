import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- GPU › Textures ----------
//
// Spec 15.3: what a texture gives past its edges, layers and cube maps,
// and shadow maps read with sample_compare. sample and sample_dir read
// the same pixels on the CPU, so those samples run with no window; the
// shadow map draws into canvases, which open none. The list of textures
// is shown, not run, as it draws.

const DRAW = "15-gpu/03-drawing.md";
const TESTS = "tests/conformance/15-gpu";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const gpuTexturesDoc: LessonDoc = {
  lead: "A texture can repeat past its edges, hold several pictures of one size as layers, be a cube map read by direction, be a canvas's depths that a fragment fn compares with (a shadow map), or come as a list a fragment fn picks from.",
  simple: <>A floor shows one small tile many times; a sky is six pictures glued into a box around you; a shadow is where something nearer the lamp hid the light. These are the ways a GPU reads pictures for them.</>,
  minutes: 6,
  before: ["speed/gpu/drawing-triangles"],
  body: (
    <>
      <H2>Past the edges</H2>
      <P>
        A floor or a wall shows one small picture many times over. <C>gpu.texture(…, edges: Edges.Repeat)</C> makes a
        texture whose <C>sample</C> past an edge reads it again, so <C>u</C> from 0 to 4 shows it four times across.
        Here a strip of four pixels is read past its right edge, each way:
      </P>
      <Ex name="gpu/edges" />
      <ModuleTable file={DRAW} number="15.3" first="`Edges`" />
      <ul className={list}>
        <li>The blending between the four nearest pixels follows the edges too: with <C>Repeat</C>, a spot near the left edge blends the first column with the last.</li>
        <li><C>edges:</C> is given to <C>gpu.texture</C> and <C>gpu.compressed_texture</C>. A canvas&apos;s texture takes the edge&apos;s pixels.</li>
        <li>The textures of one draw share their edges, as they share <C>nearest</C>: two kinds in one draw is a panic.</li>
        <li><C>texture.edges</C> is what it was made with.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/gpu/gpu.kav" line={261} symbol="Edges" />
        <SrcRef file={`${TESTS}/gpu-texture-edges-repeat-and-mirror.kav`} label="tested" />
        <SrcRef file={`${TESTS}/gpu-repeat-and-mirror-draw-past-the-edge.kav`} label="drawn on the GPU, tested" />
      </div>
      <H2>Layers</H2>
      <P>
        A texture can hold several pictures of one size, its <strong>layers</strong>: the frames of an animation, the
        ground&apos;s kinds of soil, the six faces of a sky. <C>gpu.texture(width, height, pixels, layers: n)</C> takes
        the <C>n</C> pictures one after another in <C>pixels</C>. <C>t.sample(u, v, layer)</C> reads layer{" "}
        <C>layer</C>, an <C>Int32</C>, and <C>t.sample(u, v)</C> reads layer 0:
      </P>
      <Ex name="gpu/layers" />
      <ul className={list}>
        <li>A layer below 0 reads layer 0, and one past the last reads the last, on the GPU and the CPU alike. Layers are never blended with each other.</li>
        <li><C>layers:</C> is 1 to 256, and <C>pixels</C> then has that many pictures&apos; bytes; another length is a panic.</li>
        <li>Each layer has its own <Link href="/docs/standard-library/gpu-screens/drawing-for-user-interfaces/">mipmaps</Link>, when the texture has them. <C>gpu.update</C> changes layer 0.</li>
      </ul>
      <H2>Cube maps</H2>
      <P>
        A texture of 6 square layers is also a <strong>cube map</strong>: the faces of a cube seen from its middle, for
        a sky or the reflections on a shiny thing. <C>t.sample_dir(x, y, z)</C> gives its colour in direction{" "}
        <C>(x, y, z)</C> from the middle. Only the direction counts, not its length. In a fragment fn it reads a sky:
      </P>
      <SpecCode file={DRAW} number="15.3" text={"gpu fragment fn sky("} />
      <P>
        The layers are the faces in this order, as GPUs keep them. The face is the one of the direction&apos;s largest
        part, and <C>m</C> is that part&apos;s size:
      </P>
      <ModuleTable file={DRAW} number="15.3" first="Layer" />
      <ul className={list}>
        <li><C>sample_dir</C> on a texture that isn&apos;t 6 square layers is a panic: on the CPU at the call, on the GPU at the draw. The direction <C>(0, 0, 0)</C> reads as <C>(1, 0, 0)</C>.</li>
        <li>Near a face&apos;s edge, the GPU blends the two faces that meet there, so a sky shows no seam; the CPU takes the edge pixels of one face. Away from the edges they give the same colours, up to rounding.</li>
        <li>A canvas&apos;s texture and a compressed texture have one layer and no cube: reading them by layer or by direction is a panic at the draw.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/gpu/gpu.kav" line={307} symbol="layers" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={387} symbol="sample_dir" />
        <SrcRef file={`${TESTS}/gpu-texture-layers-are-read-by-layer.kav`} label="layers, tested" />
        <SrcRef file={`${TESTS}/gpu-cube-map-is-read-by-direction.kav`} label="cube maps, tested" />
        <SrcRef file={`${TESTS}/gpu-sample-dir-needs-a-cube.kav`} label="only a cube, tested" />
      </div>
      <H2>Shadow maps</H2>
      <P>
        A canvas keeps its depths, and <C>canvas.depths()</C> gives them as a texture. A fragment fn compares a depth
        with them: <C>t.sample_compare(u, v, depth)</C> gives 1 where <C>depth</C> is as near as the depth kept there,
        or nearer, and 0 where it is farther. That is a shadow map: draw the scene from the light into a canvas, with
        depth; then, drawing it from the camera, compare each pixel&apos;s depth seen from the light with the
        canvas&apos;s. Where something nearer the light was drawn, the pixel is in its shadow. Here the light saw
        something at depth 0.5:
      </P>
      <Ex name="gpu/shadow-map" />
      <ul className={list}>
        <li>Like <C>sample</C>, it blends between the four nearest depths, each compared giving 1 or 0, so a shadow&apos;s edge is soft by one pixel of the map.</li>
        <li>A <C>Texture</C> read with <C>sample_compare</C> takes a canvas&apos;s depths, and one read with <C>sample</C> a picture. Reading one both ways is a compile error.</li>
        <li>A canvas&apos;s depths are 1, the farthest, until a frame draws them. They are kept in 24 bits, so two depths closer than about one part in 16 million compare as equal.</li>
        <li>A canvas of 4 samples a pixel has no depths to give: a panic.</li>
        <li>Only the GPU reads depths: on the CPU, <C>sample_compare</C> is a panic. In a real scene, compare a little nearer than the depth (<C>s.light_depth - 0.005</C>), so a surface doesn&apos;t shadow itself.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${DRAW}`} line={269} label="spec 15.3 · shadow maps" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={224} symbol="depths" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={322} symbol="sample_compare" />
        <SrcRef file={`${TESTS}/gpu-shadow-map-darkens-what-is-behind.kav`} label="tested" />
        <SrcRef file={`${TESTS}/gpu-texture-is-compared-or-sampled.kav`} label="compared or sampled, tested" />
        <SrcRef file={`${TESTS}/gpu-depths-are-read-by-compare-only.kav`} label="only compared, tested" />
      </div>
      <H2>A list of textures</H2>
      <P>
        A fragment fn may take a list of textures, <C>[Texture]</C>, after its single ones, and pick one by index for
        each pixel. So many things drawn in one draw each show their own material, as each instance names it:
      </P>
      <Ex name="gpu/texture-list.shown" />
      <ul className={list}>
        <li>The list is the fragment fn&apos;s last parameter. A draw&apos;s <C>textures:</C> gives the single textures first, in order, then the list&apos;s: at least one. Fewer is a panic.</li>
        <li>An index out of range gives the colour 0, all four parts, not a panic, as an item out of range does in a draw. On the CPU the same fn panics, as any index does.</li>
        <li>Each pixel finds its texture by one step for each texture of the list, so a list of hundreds costs each pixel hundreds of steps.</li>
        <li>The list&apos;s textures share their sampling (<C>nearest:</C>, <C>edges:</C>) with the draw&apos;s other textures.</li>
        <li>Not every GPU reads a list of textures. <C>gpu.limits().texture_list</C> is the most a list holds on the GPU that draws, and 0 on one that reads none (OpenGL and some older GPUs). A longer list, or any list on such a GPU, is a panic.</li>
        <li>A pipeline whose fragment fn takes a list is compiled at its first draw with each length of list. Draw it once with each length while the program loads.</li>
      </ul>
      <P>A fragment fn reads the list only as <C>xs[i].sample(u, v)</C>, each texture&apos;s first layer, and <C>xs.len()</C>. Anything else is a compile error:</P>
      <Ex name="gpu/texture-list-layer.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${DRAW}`} line={291} label="spec 15.3 · a list of textures" />
        <SrcRef file="compiler/checker/src/gpu.rs" line={173} symbol="texture_list" />
        <SrcRef file={`${TESTS}/gpu-fragment-fn-picks-from-a-list-of-textures.kav`} label="tested" />
        <SrcRef file={`${TESTS}/gpu-texture-list-is-read-by-sample.kav`} label="only sample, tested" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${DRAW}`} line={81} label="spec 15.3 · textures" />
        <SrcRef file="docs/spec/14-standard-library/24-gpu.md" label="spec 14.24 · std.gpu" />
      </div>
    </>
  ),
};
