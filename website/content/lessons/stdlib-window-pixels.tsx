import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Windows › Pixels without a GPU ----------
//
// Spec 14.22.5: win.present(pixels, width, height) shows the program's own
// pixels in a window, with no GPU. Both programs open real windows, so
// their samples are .shown; the capability error is compiled.

const FILE = "14-standard-library/22-window/05-pixels.md";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const pixelsDoc: LessonDoc = {
  lead: "win.present(pixels, width, height) shows a picture the program made pixel by pixel. It needs no GPU at all, so it works on remote desktops, in virtual machines and on machines with no GPU.",
  simple: <>Usually a GPU paints the window. <C>present</C> is the other way: you fill in every dot yourself, like a paint-by-numbers sheet, and hand the finished sheet to the window. Slower for big moving pictures, but it works on any computer.</>,
  minutes: 4,
  before: ["standard-library/windows"],
  body: (
    <>
      <P>
        <C>present</C> is a method of the window from <C>std.window</C>. Each pixel is four <C>UInt8</C>s: red, green,
        blue and opacity, from 0 to 255, row by row from the top:
      </P>
      <Ex name="window/present.shown" />
      <Note>
        This program opens a real window, so this site doesn&apos;t run it. The compiler checks it.
      </Note>
      <ModuleTable file={FILE} number="14.22.5" first="Method" />
      <H2>What it does with the pixels</H2>
      <ul className={list}>
        <li>
          The pixels are laid out as <Link href="/docs/standard-library/images/">std.image</Link> gives a picture, so{" "}
          <C>win.present(img.pixels, img.width, img.height)</C> shows an image.
        </li>
        <li>
          <strong className="text-ink">The size is a contract:</strong> <C>width</C> and <C>height</C> are at least 1,
          and <C>pixels.len()</C> is <C>width * height * 4</C>. Anything else is a panic.
        </li>
        <li>One pixel is one pixel of the screen: nothing is scaled. Where the window is larger, the rest is black; where it is smaller, the right and bottom are cut off. To fill the window, draw at <C>win.size()</C>, and again after <C>Resized</C>.</li>
        <li>Opacity is dropped: the picture shows as it would over black, and the window is opaque.</li>
        <li>The window keeps the last picture. When it is uncovered or resized, the runtime shows it again by itself.</li>
        <li>On a closed or minimized window, <C>present</C> does nothing.</li>
        <li>It needs <C>Window</C>:</li>
      </ul>
      <Ex name="window/present-needs-window.fails" />
      <H2>Where it works</H2>
      <ul className={list}>
        <li>The system copies the pixels into the window: GDI on Windows, Wayland&apos;s shared memory on Linux, CoreGraphics on macOS.</li>
        <li>
          On an <strong className="text-ink">X11</strong> session it fails with <C>WindowError.Unavailable</C>. Showing
          pixels there would load X11&apos;s library in every program at its start, so it was left out. A GPU screen
          still draws there.
        </li>
      </ul>
      <H2>A GPU where there is one, pixels where there is none</H2>
      <P>
        A window is drawn one way for as long as it is open: by a GPU screen, or by <C>present</C>. Using both on one
        window is a panic. So ask for a screen first. When <C>gpu.screen</C> fails, the window is still free for{" "}
        <C>present</C>:
      </P>
      <Ex name="window/present-or-gpu.shown" />
      <P>
        <C>gpu.screen</C> fails only when there is no GPU at all, not even a{" "}
        <Link href="/docs/standard-library/gpu-screens/drawing-without-a-usable-gpu/">software one</Link>, or when the
        GPU can&apos;t draw into this window.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.5 · pixels without a GPU" />
        <SrcRef file="docs/decisions/0157-drawing-without-a-usable-gpu.md" label="decision 0157" />
        <SrcRef file="stdlib/window/pixels.kav" line={18} symbol="present" />
        <SrcRef file="runtime/window/src/pixels.rs" line={78} symbol="present" label="copied into the window" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/window-pixels-show-or-say-why.kav`} label="shown, tested" />
        <SrcRef file={`${TESTS}/window-pixels-are-uint8s.kav`} label="UInt8s, tested" />
        <SrcRef file={`${TESTS}/window-pixels-need-window.kav`} label="needs Window, tested" />
      </div>
    </>
  ),
};
