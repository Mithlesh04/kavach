import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Images › Animated images, and Photos ----------
//
// Spec 14.29's "Animated images" (image.decode_frames, ImageFrame) and
// "Photos: turned upright and decoded smaller" (EXIF orientation and
// max_side), decision 0192; and "Pictures of floats" (image.decode_float,
// FloatImage), decision 0206; and "Pictures of 16-bit parts"
// (image.decode16, Image16). The samples hold their tiny files as
// bytes, from the conformance tests, so nothing touches the disk.

const FILE = "14-standard-library/29-image.md";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const imageFramesDoc: LessonDoc = {
  lead: "image.decode_frames gives every frame of an animated GIF or WebP file, each as the whole picture at that moment, with how long it shows. A still picture is one frame.",
  simple: <>An animated picture is a flip book: many pictures, each shown for a moment. Kavach gives you every page of the book, already drawn in full, and how long each page stays.</>,
  minutes: 3,
  before: ["standard-library/images"],
  body: (
    <>
      <P>
        Here a GIF file of three frames, 2 × 1 pixels, held in the program as bytes. Each frame comes out as an{" "}
        <C>ImageFrame</C>: its picture, and how long it shows:
      </P>
      <Ex name="image/frames" />
      <ul className={list}>
        <li>An <C>ImageFrame</C> is a record of <C>image: Image</C> and <C>duration_ms: Int</C>. It is not named <C>Frame</C>, as <C>std.gpu</C> has a <C>Frame</C>.</li>
        <li>Each frame is the whole picture, as wide and high as the file says. A file stores most frames as a smaller part drawn over the frames before it; <C>decode_frames</C> draws them, so a program never does. Each frame is ready for <Link href="/docs/standard-library/gpu-screens/">gpu.texture</Link>.</li>
        <li>A GIF frame&apos;s transparent pixels leave what is under them. After a frame, the file may clear its part to transparent, or put back the picture from before it. A WebP frame is blended over what is under it, or replaces it, as the file says.</li>
        <li>A PNG or JPEG file, or a GIF or WebP file that isn&apos;t animated, is one frame of 0 ms.</li>
      </ul>
      <H2>How long each frame shows</H2>
      <ul className={list}>
        <li><C>duration_ms</C> is the time the file gives, as it gives it. A GIF counts in hundredths of a second, so its times are multiples of 10.</li>
        <li>A frame may say 0 ms. The program chooses how to show it; web browsers show it for 100 ms.</li>
        <li>How many times the animation repeats is not given: the program chooses.</li>
      </ul>
      <H2>Too many pixels, and cut files</H2>
      <P>
        <C>most</C> counts the pixels of all the frames together, four bytes a pixel. Past it, the file is{" "}
        <C>BadImage</C> and no frame is given. For <C>decode_frames</C>, a cut file is <C>BadImage</C> too, even when
        its first frames could be read. <C>image.decode</C> reads only as far as the first frame, so it reads a file
        cut after it:
      </P>
      <Ex name="image/frames-most" />
      <ul className={list}>
        <li>A WebP file says how many frames it has, so it is refused from its header. A GIF file doesn&apos;t, so it is refused at the frame that goes past <C>most</C>.</li>
        <li>One frame&apos;s own pixels are at most <C>most</C> bytes too.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.29 · animated images" />
        <SrcRef file="stdlib/image/image.kav" line={37} symbol="pub type ImageFrame" />
        <SrcRef file="stdlib/image/image.kav" line={59} symbol="pub fn decode_frames" />
        <SrcRef file="docs/decisions/0192-gif-and-webp-images.md" label="decision 0192" />
        <SrcRef file={`${TESTS}/frames-past-most-are-bad-image.kav`} label="most, tested" />
        <SrcRef file={`${TESTS}/a-cut-gif-or-webp-file-is-bad-image.kav`} label="cut files, tested" />
      </div>
    </>
  ),
};

export const imagePhotosDoc: LessonDoc = {
  lead: "image.decode turns a JPEG photo upright as its EXIF orientation says, and max_side decodes a large photo at 1/2, 1/4 or 1/8 of its size: quicker, and with fewer pixels to hold.",
  simple: <>A phone held sideways still stores its photo the way its sensor sees it, with a note saying which way is up. Kavach reads the note and turns the photo for you. And when you only need a small picture, it reads a smaller one straight from the file.</>,
  minutes: 3,
  before: ["standard-library/images"],
  body: (
    <>
      <P>A photo of 4000 × 3000 pixels, taken with the phone held upright, shown at most 300 pixels wide. It reads a file, so it is shown here, not run:</P>
      <SpecCode file={FILE} number="14.29" text={'"photo.jpg"'} />
      <H2>Turned upright</H2>
      <P>
        A camera stores a photo as its sensor saw it, and writes in the file which way to turn it: its EXIF
        orientation. <C>image.decode</C> and <C>image.decode_frames</C> turn a JPEG file&apos;s picture as it says.
        This file is 16 × 8 pixels as stored, and says to turn it a quarter:
      </P>
      <Ex name="image/upright" />
      <ul className={list}>
        <li>The orientation&apos;s eight values turn the picture a quarter, a half or three quarters, mirror it, or both. A picture turned a quarter comes out with its width and height swapped.</li>
        <li>A file without one, or with a damaged one, or one outside 1 to 8, comes out as stored. It is not <C>BadImage</C>.</li>
        <li>Only JPEG files are turned: cameras and phones write the orientation there. A PNG, GIF or WebP file comes out as stored, even with EXIF data in it.</li>
      </ul>
      <H2>Decoded smaller</H2>
      <P>
        <C>max_side</C> is the longer side a program will show the picture at. A JPEG file whose longer side is past it
        is decoded at 1/2, 1/4 or 1/8 of its size: the smallest of these whose longer side is still at least{" "}
        <C>max_side</C>. Its sides are rounded up:
      </P>
      <Ex name="image/max-side" />
      <ul className={list}>
        <li>The picture is never smaller than asked, unless the file is. The program shrinks it the rest of the way; resizing is a package&apos;s job.</li>
        <li>PNG, GIF and WebP files, and lossless JPEG files, can&apos;t be decoded smaller: they come out whole, whatever <C>max_side</C> is. So <C>decode_frames</C> has no <C>max_side</C>.</li>
        <li>The default, 65,535, is an <C>Image</C>&apos;s largest side, so a picture comes out whole.</li>
        <li><C>most</C> counts the picture at its full size, from its header, whatever size it comes out at. A progressive JPEG file keeps data for every pixel of its full size while it is decoded, so a smaller size doesn&apos;t make a larger file safe. A program that reads large photos raises <C>most</C>.</li>
      </ul>
      <P>
        A <C>max_side</C> below 1 breaks <C>decode</C>&apos;s contract, <C>require max_side &gt;= 1</C>, so it panics. One
        the compiler can see, such as <C>max_side: 0</C>, is a compile error:
      </P>
      <Ex name="image/max-side.panics" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.29 · photos" />
        <SrcRef file="stdlib/image/image.kav" line={49} symbol="pub fn decode" />
        <SrcRef file={`${TESTS}/jpeg-exif-orientation-turns-the-picture-upright.kav`} label="turned upright, tested" />
        <SrcRef file={`${TESTS}/decode-max-side-reduces-a-jpeg.kav`} label="decoded smaller, tested" />
        <SrcRef file={`${TESTS}/decode-max-side-leaves-other-formats-whole.kav`} label="other formats whole, tested" />
        <SrcRef file={`${TESTS}/decode-max-side-below-1-panics.kav`} label="max_side below 1, tested" />
      </div>
    </>
  ),
};

export const imageFloatsDoc: LessonDoc = {
  lead: "image.decode_float reads a Radiance (.hdr) or OpenEXR (.exr) file into a FloatImage: four Float32s a pixel, in linear light, where a colour may be far brighter than white.",
  simple: <>A normal picture stops at white: the brightest a screen shows. But the sun in a sky is many times brighter than a white wall. HDR files keep those bright colours as plain numbers that can go past 1.0, so a game can light its world from them.</>,
  minutes: 3,
  before: ["standard-library/images"],
  body: (
    <>
      <P>
        A Radiance file of 2 × 1 pixels, held in the program as bytes: one pixel white, one six times as bright. Then
        the same file with too small a <C>most</C>:
      </P>
      <Ex name="image/float" />
      <ModuleTable file="29-image.md" number="14.29" first="Function or method" heading="Pictures of floats" />
      <ul className={list}>
        <li>A <C>FloatImage</C> is a record of <C>width</C>, <C>height</C> and <C>pixels: [Float32]</C>: four for each pixel, red, green, blue and opacity, row by row from the top. Its sides are 1 to 65,535, as an <C>Image</C>&apos;s.</li>
        <li>The parts are linear light, as the file stores them, not sRGB. 1.0 is the white of a screen, and a part may be far past it. A file without opacity gives 1.0.</li>
        <li>The two kinds are told apart by their first bytes. <C>image.decode</C> doesn&apos;t read them, and <C>decode_float</C> doesn&apos;t read PNG, JPEG, GIF or WebP files.</li>
        <li>A file that is neither, or one cut or damaged, is <C>BadImage</C>.</li>
      </ul>
      <H2>Too many pixels</H2>
      <P>
        <C>most</C> counts four bytes a part, sixteen a pixel. The default, 64,000,000, is 4,000,000 pixels: 2000 ×
        2000. A 4096 × 2048 sky needs more, so a program says so: <C>image.decode_float(bytes, most: 200_000_000)</C>.
        A picture past it, or with a side outside 1 to 65,535, is <C>BadImage</C>, refused from its header before its
        pixels are read. A negative <C>most</C> breaks the contract; a known one is a compile error:
      </P>
      <Ex name="image/float-most.fails" />
      <H2>The two file kinds</H2>
      <ul className={list}>
        <li><strong className="text-ink">Radiance</strong> stores three 8-bit numbers sharing one exponent a pixel (RGBE), in rows stored flat or run-length coded. A part is its number times 2<sup>exponent − 136</sup>, and 0 when the exponent is 0, so a part written as 1.0 reads as 1.0. The file&apos;s <C>EXPOSURE</C> line is ignored.</li>
        <li>Only Radiance rows from the top, each from the left, are read (the size line <C>-Y height +X width</C>, as nearly every file has), and only RGB: a file in another order, or of XYZ colours, is <C>BadImage</C>.</li>
        <li><strong className="text-ink">OpenEXR</strong> is read through the <C>exr</C> crate. The first layer with red, green and blue channels (and <C>A</C> if it has one) is read, at its largest size. Half, float and 32-bit whole channels all come as <C>Float32</C>.</li>
        <li>Every OpenEXR compression is read except HTJ2K. Files of deep data and files with subsampled channels are <C>BadImage</C>. <C>most</C> counts every layer in the file together.</li>
      </ul>
      <Note>
        Not yet: giving a <C>FloatImage</C> to the GPU. It waits for textures of floats in <C>std.gpu</C>.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.29 · pictures of floats" />
        <SrcRef file="docs/decisions/0206-openexr-through-exr.md" label="decision 0206" />
        <SrcRef file="stdlib/image/image.kav" line={72} symbol="pub type FloatImage" />
        <SrcRef file="stdlib/image/image.kav" line={94} symbol="pub fn decode_float" />
        <SrcRef file="runtime/image/src/hdr.rs" line={155} symbol="fn linear" label="Radiance's parts" />
        <SrcRef file="runtime/image/src/openexr.rs" line={23} symbol="decode" label="OpenEXR, read" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/radiance-and-openexr-files-decode-to-floats.kav`} label="both kinds, tested" />
        <SrcRef file={`${TESTS}/a-float-picture-past-most-is-bad-image.kav`} label="most, tested" />
        <SrcRef file={`${TESTS}/a-cut-or-other-float-file-is-bad-image.kav`} label="cut files, tested" />
        <SrcRef file={`${TESTS}/decode-float-requires-a-most-of-zero-or-more.kav`} label="negative most, tested" />
      </div>
    </>
  ),
};

export const imageSixteenDoc: LessonDoc = {
  lead: "image.decode16 reads a PNG file into an Image16, sixteen bits a part, and image.png16 writes one: for heightmaps and normal maps, which 8 bits a part would round to 256 steps.",
  simple: <>A height map stores how high the ground is at each spot. With only 256 steps, a smooth hill turns into stairs. Sixteen bits give 65,536 steps, so the hill stays smooth.</>,
  minutes: 3,
  before: ["standard-library/images"],
  body: (
    <>
      <P>
        Here a 2 × 1 heightmap of two close heights is written as a PNG of 16 bits a part and read back, then read
        with <C>image.decode</C>, which keeps only the high 8 bits. Last, a file of 8 bits a part is widened:
      </P>
      <Ex name="image/sixteen" />
      <ModuleTable file="29-image.md" number="14.29" first="Function or method" heading="Pictures of 16-bit parts" />
      <ul className={list}>
        <li>An <C>Image16</C> is a record of <C>width</C>, <C>height</C> and <C>pixels: [UInt16]</C>: four for each pixel, red, green, blue and opacity, row by row from the top. Its sides are 1 to 65,535, as an <C>Image</C>&apos;s. It is a type of its own, so <C>Image</C> stays as every program reads it.</li>
        <li>A file of 8 bits a part, or fewer, or with a palette, is widened: a part <C>v</C> is <C>v * 257</C>, so 255 is 65,535 and the steps stay even. A grey picture&apos;s three parts are the same, and a picture without opacity is fully opaque, 65,535.</li>
        <li>The parts are the file&apos;s numbers, as they are: sRGB for a colour photo, a value for a heightmap or a normal map. A colour profile in the file is ignored.</li>
        <li>Only PNG files are read: JPEG, GIF and WebP files store 8 bits a part, and <C>image.decode</C> reads them. Other bytes, or a cut or damaged PNG file, are <C>BadImage</C>.</li>
        <li><C>most</C> counts two bytes a part, eight a pixel: the default, 64,000,000, is about 2828 × 2828 pixels. A picture past it, or with a side outside 1 to 65,535, is <C>BadImage</C>, refused from the header. A negative <C>most</C> breaks the contract.</li>
      </ul>
      <P>
        To draw it, give its parts to{" "}
        <Link href="/docs/standard-library/gpu-screens/drawing-for-user-interfaces/#16-bit-textures">gpu.texture16</Link>.
        A heightmap&apos;s height is one part, so it goes as one channel:
      </P>
      <SpecCode file="14-standard-library/24-gpu.md" number="14.24.1" text={"gpu.texture16(map.width, map.height, heights, channels: 1)"} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.29 · pictures of 16-bit parts" />
        <SrcRef file="stdlib/image/image.kav" line={105} symbol="pub type Image16" />
        <SrcRef file="stdlib/image/image.kav" line={125} symbol="pub fn decode16" />
        <SrcRef file="stdlib/image/image.kav" line={158} symbol="pub fn png16" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/png16-and-decode16-keep-16-bit-parts.kav`} label="round trip, tested" />
        <SrcRef file={`${TESTS}/decode16-widens-8-bit-parts.kav`} label="widened, tested" />
        <SrcRef file={`${TESTS}/decode16-reads-only-png-files.kav`} label="only PNG, tested" />
        <SrcRef file={`${TESTS}/a-16-bit-picture-past-most-is-bad-image.kav`} label="most, tested" />
        <SrcRef file={`${TESTS}/decode16-requires-a-most-of-zero-or-more.kav`} label="negative most, tested" />
      </div>
    </>
  ),
};
