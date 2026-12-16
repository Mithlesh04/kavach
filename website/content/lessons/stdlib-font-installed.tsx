import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, P, SpecCode } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Fonts › Installed fonts ----------
//
// Spec 14.31.1: font.installed(), font.fallback(text) and installed.load().
// What fonts a machine has is about that machine, so the sample prints
// only true or false, never a family or a path.

const FILE = "14-standard-library/31-font.md";

export const fontInstalledDoc: LessonDoc = {
  lead: "A program can use the fonts the machine has instead of shipping each one, and find a fallback: an installed font with the glyphs another font lacks. Kavach shapes and draws them itself, so text looks the same on every system.",
  simple: <>Your app ships one font for English. Someone types Japanese, and that font has no Japanese letters. Instead of boxes, the app asks which installed font has them, and draws those letters with it.</>,
  minutes: 3,
  before: ["standard-library/fonts"],
  body: (
    <>
      <SpecCode file={FILE} number="14.31.1" text={"fn fonts()"} />
      <ModuleTable file={FILE} number="14.31.1" first="Function or method" />
      <P>
        Here a program checks that it finds fonts, and a font for Japanese. Which fonts a machine has is about that
        machine, so the sample prints only true or false:
      </P>
      <Ex name="font/installed" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>An <C>InstalledFont</C> is <C>family</C> (<C>Segoe UI</C>), <C>style</C> (<C>Regular</C>, <C>Bold</C>), from the font&apos;s own names in English where it has them, and <C>path</C>, its file.</li>
        <li>The system is only asked where its fonts are: on Windows, the <C>Fonts</C> folders of Windows and of the user; on Linux, <C>/usr/share/fonts</C>, <C>/usr/local/share/fonts</C>, <C>~/.local/share/fonts</C> and <C>~/.fonts</C>; on macOS, <C>/System/Library/Fonts</C>, <C>/Library/Fonts</C> and <C>~/Library/Fonts</C>. They are looked for once a run.</li>
        <li>A file holding several fonts (<C>.ttc</C>) gives its first, as <C>font.load</C> reads it.</li>
        <li><C>fallback</C> tries first the families the system&apos;s own text falls back to (on Windows: Segoe UI, Segoe UI Symbol, Segoe UI Emoji, Nirmala UI, Microsoft YaHei and others), then the rest by family; each family&apos;s regular style before its others.</li>
        <li>Spaces and control characters don&apos;t need a glyph.</li>
        <li>A machine with no fonts, as a container, gives <C>[]</C> and <C>none</C>. So does the fake <C>System</C> of a test, on every machine.</li>
      </ul>
      <P>
        Listing the fonts says something about the machine, as its other details do (see{" "}
        <Link href="/docs/standard-library/the-machine/">The Machine</Link>), so it needs <C>System</C>.{" "}
        <C>installed.load()</C> reads only an installed font&apos;s file, so it needs no <C>Fs.read</C>:
      </P>
      <Ex name="font/installed-system.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.31.1 · installed fonts" />
        <SrcRef file="stdlib/font/font.kav" line={133} symbol="installed" />
        <SrcRef file="stdlib/font/font.kav" line={144} symbol="fallback" />
        <SrcRef file="tests/conformance/14-standard-library/font-installed-fonts-and-fallback.kav" label="installed and fallback, tested" />
        <SrcRef file="docs/decisions/0121-fonts-through-rustybuzz.md" label="decision 0121" />
      </div>
    </>
  ),
};

// ---------- Fonts › System fonts ----------
//
// Spec 14.31.2: font.system_ui() and font.fixed_width(). The family is
// about this machine, so the run sample prints only true or false; the
// test sample shows the fixed fonts a fake System gives.

export const fontSystemDoc: LessonDoc = {
  lead: "font.system_ui() and font.fixed_width() say which font family the system draws its own text in, and its fixed-width one for code, each with its size in points. A program can then draw its text as the system does.",
  simple: <>Every computer has a favourite font for its own menus and buttons. Your app can ask which one it is, and how big, so its text looks at home on that computer.</>,
  minutes: 3,
  before: ["standard-library/fonts/installed-fonts"],
  body: (
    <>
      <SpecCode file={FILE} number="14.31.2" text={"font.system_ui()"} />
      <ModuleTable file={FILE} number="14.31.2" first="Function" />
      <P>
        Which font a system uses is about that machine, so this sample prints only true or false:
      </P>
      <Ex name="font/system" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong>Sizes are in points</strong>, as people choose them. A point is 4/3 of a pixel at scale 1, so <C>f.shape(text, ui.size * 4.0 / 3.0 * win.scale())</C> draws text as large as the system&apos;s own.</li>
        <li><strong>The family is a name.</strong> It may not be installed, as on a server. <C>font.installed()</C> finds its files, and a program keeps a font of its own for when it finds none.</li>
        <li><C>Sans</C>, <C>Sans-serif</C> and <C>Monospace</C> name no font of their own. Each is given as the first installed of a short list of usual families (DejaVu, Noto, Liberation, then Helvetica Neue and Arial, or Menlo and Courier New), or as itself where none is installed.</li>
      </ul>
      <P>Where each system&apos;s answer comes from:</P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong>Windows</strong> gives the font of its message boxes, Segoe UI at 9 points by default. Windows has no setting for a fixed-width font, so it is Consolas, at the interface font&apos;s size.</li>
        <li><strong>Linux</strong> gives GTK&apos;s <C>gtk-font-name</C>, from the <C>settings.ini</C> that{" "}
          <Link href="/docs/standard-library/windows/desktop-preferences/">desktop preferences</Link> read: the family, then the size. A style such as <C>Bold</C> between them is dropped, and a size in <C>px</C> is made points. The fixed-width font is <C>Monospace</C>, at the same size.</li>
        <li><strong>Where a system doesn&apos;t say</strong>, as on macOS for now, they are <C>Sans</C> at 10 points and <C>Monospace</C> at 10, GTK&apos;s own defaults.</li>
      </ul>
      <P>
        Under <C>kavach test</C>, with <C>System</C> faked, they are always Noto Sans and Noto Sans Mono at 10 points,
        never the machine&apos;s. So a test of a program&apos;s sizes gives the same answer everywhere:
      </P>
      <Ex name="font/system-fake.test" />
      <P>They need <C>System</C>, as the installed fonts do:</P>
      <Ex name="font/system-needs.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.31.2 · the system's fonts" />
        <SrcRef file="stdlib/font/font.kav" line={154} symbol="pub fn system_ui" />
        <SrcRef file="stdlib/font/font.kav" line={162} symbol="pub fn fixed_width" />
        <SrcRef file="tests/conformance/14-standard-library/font-system-fonts-have-a-family-and-a-size.kav" label="a family and a size, tested" />
        <SrcRef file="tests/conformance/14-standard-library/font-system-fonts-are-fake-under-test.kav" label="faked under test, tested" />
        <SrcRef file="tests/conformance/14-standard-library/font-system-fonts-need-system.kav" label="System, tested" />
      </div>
    </>
  ),
};
