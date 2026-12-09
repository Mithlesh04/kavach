import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Windows › Desktop preferences ----------
//
// Spec 14.22.4: window.preferences() reads what the person chose for the
// desktop, and PreferencesChanged says it changed. On Linux the desktop
// portal is read over D-Bus first (decision 0198). Reading the real
// preferences would print this machine's settings, so the sample that runs
// makes a Preferences by hand; the one that reads them is .shown.

const FILE = "14-standard-library/22-window/04-desktop-preferences.md";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const preferencesDoc: LessonDoc = {
  lead: "window.preferences() reads how the person set up their desktop: dark or light, the accent colour, high contrast, less motion, larger text, and how fast a caret blinks, a wheel scrolls and a double click is, so a program looks and answers the way they asked.",
  simple: <>Some people like a dark screen, some need bigger letters, some get dizzy from moving things. They set this once for their whole computer. <C>window.preferences()</C> lets your program ask what they chose, and follow it.</>,
  minutes: 5,
  before: ["standard-library/windows"],
  body: (
    <>
      <P>
        <C>window.preferences()</C> comes from <C>std.window</C> and gives a <C>Preferences</C> record. A program picks
        its colours, text size and animations from it. Here the record is made by hand, so the output is the same on
        every machine:
      </P>
      <Ex name="window/preferences" />
      <H2>The fields</H2>
      <ModuleTable file={FILE} number="14.22.4" first="Field" />
      <ul className={list}>
        <li><C>Theme</C> is a union of <C>Theme.Light</C> and <C>Theme.Dark</C>, from <C>std.window</C> too.</li>
        <li>
          The accent&apos;s parts go from 0 to 1, in linear light, as <C>frame.clear</C> takes them. The system gives
          the colour in sRGB, and it is converted, so it shows as the person chose it.
        </li>
        <li>
          <C>caret_blink_ms</C> is half of one blink: how long the caret stays shown, and then hidden. <C>0</C> means
          it doesn&apos;t blink. <C>wheel_lines</C> is <C>0</C> where the person chose a page at a time.
        </li>
        <li>
          The last four fields have defaults in the record, so a <C>Preferences</C> made by hand, as above, may leave
          them out.
        </li>
        <li>It needs <C>Window</C>: what a person chose says something about them.</li>
        <li>It is a function of the module, not of a window, so a program can choose its colours before it opens one.</li>
      </ul>
      <H2>When the person changes them</H2>
      <P>
        Every open window gets <C>Event.PreferencesChanged</C> when the preferences change. It carries nothing: read
        them again. It comes without <C>listen_input()</C>:
      </P>
      <Ex name="window/preferences-live.shown" />
      <Note>
        This program opens a real window and reads this machine&apos;s settings, so this site doesn&apos;t run it. The
        compiler checks it.
      </Note>
      <ul className={list}>
        <li>The runtime looks again when the system says its theme changed, and when a window gets the keyboard back, as after the person changed a setting in another program.</li>
        <li>Where a system doesn&apos;t say, a field has its default: <C>Light</C>, the accent <C>(r: 0.0, g: 0.19, b: 0.66)</C> (Windows&apos; default blue, <C>#0078D4</C>, in linear light), no high contrast, no reduced motion, text scale 1, and the defaults in the table for the last four. A server, or a program with no windows, gets these too.</li>
        <li>
          <strong className="text-ink">Double clicks.</strong> A window counts{" "}
          <Link href="/docs/standard-library/windows/#text-input">clicks</Link> with <C>double_click_ms</C> and{" "}
          <C>double_click_distance</C>, as the runtime last read them: when the first window opened, or at the last look
          for a change.
        </li>
      </ul>
      <H2>Which systems give what</H2>
      <ul className={list}>
        <li><strong className="text-ink">Windows</strong> gives all nine fields.</li>
        <li>
          <strong className="text-ink">Linux</strong> reads the desktop portal first, which GNOME and KDE fill, over
          D-Bus (decision 0198). It gives the theme, the accent, high contrast and reduced motion. What the portal
          doesn&apos;t give, or gives as &quot;no preference&quot;, comes from GTK&apos;s settings: the{" "}
          <C>GTK_THEME</C> variable and GTK&apos;s <C>settings.ini</C>. They also give the caret&apos;s blink and the
          double click. Neither gives the text scale or the wheel&apos;s step, so those are the defaults. A portal that
          doesn&apos;t answer within half a second counts as none.
        </li>
        <li><strong className="text-ink">macOS</strong> gives the defaults for now.</li>
        <li>
          Under <C>kavach test</C>, the <C>Window</C> fake gives preferences of its own, never the machine&apos;s. See{" "}
          <Link href="/docs/errors/testing/">Testing</Link>.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.4 · desktop preferences" />
        <SrcRef file="docs/decisions/0155-desktop-preferences.md" label="decision 0155" />
        <SrcRef file="docs/decisions/0198-dbus-on-linux.md" label="decision 0198 · D-Bus" />
        <SrcRef file="stdlib/window/desktop.kav" line={23} symbol="Preferences" />
        <SrcRef file="stdlib/window/desktop.kav" line={37} symbol="preferences" />
        <SrcRef file="stdlib/window/desktop.kav" line={65} symbol="linear" label="sRGB to linear" />
        <SrcRef file="runtime/process/src/desktop.rs" line={88} symbol="read" label="read from the system" />
        <SrcRef file="runtime/process/src/portal.rs" line={105} symbol="read" label="the portal on Linux" />
        <SrcRef file="runtime/window/src/preferences.rs" line={45} symbol="look" label="PreferencesChanged" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/window-preferences-are-a-record.kav`} label="the record, tested" />
        <SrcRef file={`${TESTS}/window-preferences-are-in-range.kav`} label="in range, tested" />
        <SrcRef file={`${TESTS}/window-preferences-caret-wheel-and-click-are-in-range.kav`} label="caret, wheel and click, tested" />
        <SrcRef file={`${TESTS}/window-preferences-made-without-the-input-fields.kav`} label="made without them, tested" />
        <SrcRef file={`${TESTS}/window-preferences-changed-is-an-event.kav`} label="the event, tested" />
        <SrcRef file={`${TESTS}/window-preferences-need-window.kav`} label="needs Window, tested" />
      </div>
    </>
  ),
};
