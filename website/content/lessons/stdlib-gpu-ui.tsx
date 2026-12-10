import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- GPU Screens › Drawing for user interfaces ----------
//
// Spec 14.24.1: clipping, masks, premultiplied blending, 4-sample smooth
// edges, canvases and texture updates. A canvas draws off the screen and
// opens no window, so these samples run on the GPU of the machine that
// builds the site and read the pixels back. With no GPU, each says so.

const FILE = "14-standard-library/24-gpu.md";
const TESTS = "tests/conformance/14-standard-library";

export const gpuUiDoc: LessonDoc = {
  lead: "A user interface draws thousands of small shapes a frame. std.gpu clips them to a box, masks them to a rounded shape, smooths their edges, draws into canvases off the screen, and changes part of a texture as a glyph atlas grows.",
  simple: <>Think of a scrolled list in an app: the rows must not spill out of their box, the box has round corners, and text must look sharp. These are the tools a UI library builds that on.</>,
  minutes: 7,
  before: ["standard-library/gpu-screens"],
  body: (
    <>
      <P>
        These are building blocks for a UI library, not a UI library. A frame keeps a state that every draw after it
        follows: a clip, a mask and a way of blending. A panel clips to its scrolled box and draws its text only inside
        its rounded shape:
      </P>
      <SpecCode file={FILE} number="14.24.1" text={"fn panel(frame: Frame, ui: Ui)"} />
      <H2>Canvases: drawing off the screen</H2>
      <P>
        A canvas is a picture off the screen. You draw into it as into a window, then read its pixels back or draw
        from it as a texture. It opens no window, so it works where there is no screen, given a GPU. Here a 4 × 4
        canvas is cleared red and read back:
      </P>
      <Ex name="gpu/canvas" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A new canvas is transparent black: all four parts of every pixel are 0.</li>
        <li><C>canvas.pixels()</C> gives four bytes a pixel (red, green, blue, opacity), row by row from the top, as the last frame shown left them. It waits for the GPU.</li>
        <li>A canvas&apos;s frame is a <C>Frame</C> like a screen&apos;s, with every method below. It doesn&apos;t wait for the screen&apos;s refresh.</li>
        <li>It needs <C>Window</C>, as all drawing does, though it opens no window.</li>
      </ul>
      <ModuleTable file={FILE} number="14.24.1" first="Function or method" />
      <P>A draw into a canvas can&apos;t read that canvas&apos;s own texture: a picture can&apos;t be read while it is drawn.</P>
      <Ex name="gpu/canvas-reads-itself.panics" />
      <H2>Canvases of floats</H2>
      <P>
        A canvas of bytes keeps each part of a colour from 0 to 1, in 256 steps. A lit scene&apos;s colours go past
        white, and are made to fit the screen only at the end. A later pass&apos;s normals and positions are not
        colours at all. A canvas made with <C>format:</C> keeps floats, which <C>canvas.floats()</C> reads back:
      </P>
      <Ex name="gpu/float-canvas" />
      <ModuleTable file={FILE} number="14.24.1" first="`PixelFormat`" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A fragment fn&apos;s colour goes into a canvas of floats as it is: linear, and not cut to 0 to 1. <C>Float11</C> keeps no sign, so a part below 0 is 0.</li>
        <li>A float keeps few digits: a 16-bit float about 3, so 2000.5 is 2000.0; an 11-bit float about 2, so it is 1984.0.</li>
        <li><C>canvas.floats()</C> gives four floats a pixel, with a <C>Float11</C> canvas&apos;s opacity 1. <C>pixels()</C> on a canvas of floats, or <C>floats()</C> on one of bytes, is a panic.</li>
        <li>Its texture gives a fragment fn the floats as they are, past 1 too.</li>
        <li>Every GPU draws into <C>Float16</C>. A GPU that can&apos;t draw into <C>Float11</C> makes <C>gpu.canvas</C> fail with <C>Unavailable</C>.</li>
      </ul>
      <H2>Several pictures at once</H2>
      <P>
        Deferred shading draws a scene once into several canvases: each pixel&apos;s colour into one, its normal into
        another, and lights the picture from them later. <C>canvas.frame(also: [b])</C> draws into the canvas and the
        canvases <C>also</C> names at once. A fragment fn giving a record of colours puts its first field into the
        canvas and the others into <C>also</C>, in order:
      </P>
      <Ex name="gpu/several-pictures" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>also</C> has at most 3 canvases, so a frame draws into at most 4 pictures, as every GPU can. Each is as big as the canvas, with as many samples, and their formats may differ. Anything else is a panic.</li>
        <li>The pipeline&apos;s fragment fn gives as many colours as the frame has pictures, or the draw is a panic. See <Link href="/docs/speed/gpu/drawing-triangles/#several-colours-at-once">Several colours at once</Link>.</li>
        <li><C>frame.clear</C> clears every picture. <C>frame.show()</C> finishes them all, and each canvas&apos;s pixels and texture show what it got.</li>
        <li>Such a pipeline is compiled at its first draw, for the formats it draws into: draw it once while the program loads.</li>
      </ul>
      <P>
        A canvas also keeps its depths, and <C>canvas.depths()</C> gives them as a texture a fragment fn compares
        with: a <Link href="/docs/speed/gpu/textures/#shadow-maps">shadow map</Link>.
      </P>
      <H2>How a frame draws</H2>
      <ModuleTable file={FILE} number="14.24.1" first="Method" />
      <P>
        <strong className="text-ink">Clipping.</strong> <C>set_clip</C> keeps draws inside a rectangle, in pixels from
        the frame&apos;s top left. Here a white square over the whole canvas changes only its left half, until{" "}
        <C>clear_clip</C>:
      </P>
      <Ex name="gpu/clip" />
      <P>
        <strong className="text-ink">Masks.</strong> For a shape that isn&apos;t a rectangle, such as a box with
        rounded corners, a draw with <C>Mask.Write</C> marks the pixels it covers and colours none. After that,{" "}
        <C>Mask.Inside</C> draws only on marked pixels, and <C>Mask.Outside</C> only on the others. Here the left half
        is marked, then red is drawn inside and blue outside:
      </P>
      <Ex name="gpu/mask" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A pixel is marked or not: marking it twice marks it once. Masks don&apos;t nest.</li>
        <li>A rectangle is cheaper with <C>set_clip</C> than with a mask.</li>
        <li><C>set_clip</C> with a negative number is a panic. A rectangle past the frame&apos;s edges is cut to them.</li>
        <li>A new frame starts with no clip, no mask and plain blending.</li>
        <li>A pipeline&apos;s first draw with a mask or premultiplied blending compiles that form of it. Draw it once while the program loads, so no frame waits for it.</li>
      </ul>
      <P>
        To find those forms before the program runs, build it with <C>KAVACH_PAR_LOG=1 kavach build</C>. It lists
        every pipeline the program can make, each <C>gpu.pipeline</C> call with its fns and its place, then the forms
        a pipeline can be compiled in at its first draw: premultiplied blending when a frame&apos;s{" "}
        <C>set_premultiplied</C> gets anything but <C>false</C>, and each mask <C>set_mask</C> gets (all three when
        the mask isn&apos;t written out). Each note the program gives while it runs is one of them:
      </P>
      <SpecCode file={FILE} number="14.24.1" text={"kavach: forms a pipeline is compiled in at its first draw"} lang="text" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="compiler/driver/src/draw_forms.rs" line={106} label="draw_forms.rs · the list" />
      </div>
      <P>
        <strong className="text-ink">Premultiplied blending.</strong> With <C>set_premultiplied(true)</C>, a fragment
        fn&apos;s red, green and blue are taken as already multiplied by its opacity, as pictures with soft edges keep
        them. This avoids dark fringes around text and icons.
      </P>
      <H2>Smooth edges</H2>
      <P>
        With <C>samples: 4</C>, on <C>gpu.screen</C> or <C>gpu.canvas</C>, each pixel is drawn from 4 samples and
        blended when shown. A pixel that a triangle&apos;s edge crosses is then partly coloured, so the edge looks
        smooth, not stepped:
      </P>
      <Ex name="gpu/smooth" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It costs the GPU about four times the memory for the picture.</li>
        <li><C>samples</C> is 1 or 4; any other number is a panic.</li>
      </ul>
      <H2>Textures for text and pictures</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong className="text-ink">One channel.</strong> <C>channels: 1</C> takes one byte a pixel, a quarter of the memory. <C>sample</C> gives the value as red: <C>(value, 0.0, 0.0, 1.0)</C>. It is a value, not a colour, as a glyph atlas&apos;s coverage is (see <Link href="/docs/standard-library/fonts/">Fonts</Link>).</li>
        <li><strong className="text-ink">Nearest pixel.</strong> <C>nearest: true</C> samples the pixel under the spot instead of blending the four nearest: for pixel art, and for a glyph atlas drawn at its own size. The textures of one draw are all nearest, or none is.</li>
        <li><strong className="text-ink">Mipmaps.</strong> <C>mipmaps: true</C> has the GPU make smaller copies of a texture, each half as wide and high, down to 1 × 1. A fragment fn then reads the copy that fits the size it is drawn at, so a far texture doesn&apos;t flicker. They take a third more memory, and are made again after each <C>gpu.update</C>. On the CPU, <C>sample</C> reads the texture itself. A canvas&apos;s texture has none.</li>
        <li><strong className="text-ink">Changing part of a texture.</strong> <C>gpu.update(t, x, y, width, height, pixels)</C> changes only that part, on the GPU and in <C>t</C>, so <C>sample</C> on the CPU sees it too.</li>
      </ul>
      <P>Here one pixel of a 2 × 2 one-channel texture is set, and the others stay:</P>
      <Ex name="gpu/texture-update" />
      <P>
        <C>t</C> is an <Link href="/docs/functions/inout-parameters/">inout</Link> parameter, so it is a <C>let</C>. A part past
        the texture&apos;s edges, the wrong number of bytes, or a texture only the GPU reads is a panic. A glyph atlas
        that grows sends only its new rows, and makes a new texture only when it gets taller:
      </P>
      <SpecCode file={FILE} number="14.24.1" text={"atlas = atlas.add(sans, typed)"} />
      <H2>16-bit textures</H2>
      <P>
        A heightmap with 8 bits a part has only 256 heights, so a hill shows terraces. A normal map&apos;s fine
        directions round the same way. <C>gpu.texture16(width, height, pixels, channels: 4)</C> takes a{" "}
        <C>[UInt16]</C>, each part 0 to 65,535, as an{" "}
        <Link href="/docs/standard-library/images/pictures-of-16-bit-parts/">Image16</Link> holds them:
      </P>
      <Ex name="gpu/texture16" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It takes <C>channels</C> (4 or 1) and <C>nearest</C> as <C>gpu.texture</C> does, and twice the GPU memory of 8 bits a part. <C>texture.bits</C> is 16 for it, and 8 for every other texture.</li>
        <li><C>sample</C> gives each part as <C>part / 65_535</C>, a value from 0 to 1, on the GPU and on the CPU alike. It is not changed from sRGB: a heightmap or a normal map holds values, not colours.</li>
        <li>A GPU that can&apos;t read 16-bit textures gives <C>GpuError.Unavailable</C>. Vulkan, Direct3D 12 and Metal GPUs can.</li>
      </ul>
      <P>Changing part of a 16-bit texture is still an open question, so <C>gpu.update</C> on one is a panic:</P>
      <Ex name="gpu/update16.panics" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/gpu/gpu.kav" line={460} symbol="texture16" />
        <SrcRef file={`${TESTS}/gpu-16-bit-texture-samples-its-parts.kav`} label="16-bit, tested" />
        <SrcRef file={`${TESTS}/gpu-16-bit-texture-reaches-the-gpu-whole.kav`} label="on the GPU, tested" />
        <SrcRef file={`${TESTS}/gpu-update-of-a-16-bit-texture-panics.kav`} label="update, tested" />
      </div>
      <Note>
        Not built yet, and listed as open questions in the spec: changing a layer other than the first with{" "}
        <C>gpu.update</C>. HDR output is built: see{" "}
        <Link href="/docs/standard-library/gpu-screens/present-modes/#hdr-screens">HDR screens</Link>. Lines, points and other blending are built:
        see <Link href="/docs/speed/gpu/drawing-triangles/#lines-and-points">Drawing triangles</Link>.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.24.1 · drawing for user interfaces" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={61} symbol="set_clip" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={163} symbol="Canvas" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={159} symbol="PixelFormat" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={174} symbol="also" label="frame(also:)" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={445} symbol="update" />
        <SrcRef file="stdlib/gpu/gpu.kav" line={311} symbol="mipmaps" />
        <SrcRef file="docs/decisions/0215-float-canvases-and-several-pictures.md" label="decision 0215" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/gpu-clip-keeps-draws-inside.kav`} label="clip, tested" />
        <SrcRef file={`${TESTS}/gpu-mask-limits-draws.kav`} label="masks, tested" />
        <SrcRef file={`${TESTS}/gpu-premultiplied-blending.kav`} label="premultiplied, tested" />
        <SrcRef file={`${TESTS}/gpu-four-samples-smooth-an-edge.kav`} label="4 samples, tested" />
        <SrcRef file={`${TESTS}/gpu-update-changes-part-of-a-texture.kav`} label="update, tested" />
        <SrcRef file={`${TESTS}/gpu-float-canvas-keeps-colours-past-one.kav`} label="floats, tested" />
        <SrcRef file={`${TESTS}/gpu-frame-draws-into-several-canvases.kav`} label="several pictures, tested" />
        <SrcRef file={`${TESTS}/gpu-mipmaps-average-a-far-texture.kav`} label="mipmaps, tested" />
      </div>
    </>
  ),
};
