import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, P, SpecCode } from "./parts";

// ---------- Images › Animated images, and Photos ----------
//
// Spec 14.29's "Animated images" (image.decode_frames, ImageFrame) and
// "Photos: turned upright and decoded smaller" (EXIF orientation and
// max_side), decision 0192. The samples hold their tiny files as bytes,
// from the conformance tests, so nothing touches the disk.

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
