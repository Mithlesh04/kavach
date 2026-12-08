import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Windows › Desktop preferences ----------
//
// Spec 14.22.4: window.preferences() reads what the person chose for the
// desktop, and PreferencesChanged says it changed. Reading the real
// preferences would print this machine's settings, so the sample that runs
// makes a Preferences by hand; the one that reads them is .shown.

const FILE = "14-standard-library/22-window/04-desktop-preferences.md";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const preferencesDoc: LessonDoc = {
  lead: "window.preferences() reads how the person set up their desktop: dark or light, the accent colour, high contrast, less motion and larger text, so a program can look the way they asked.",
  simple: <>Some people like a dark screen, some need bigger letters, some get dizzy from moving things. They set this once for their whole computer. <C>window.preferences()</C> lets your program ask what they chose, and follow it.</>,
  minutes: 4,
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
          The accent&apos;s parts go from 0 to 1. <C>frame.clear</C> takes linear parts, and the accent is meant to be
          linear too, so it shows as the person chose it. Not built yet: today the parts are sRGB, so the accent drawn
          as it is shows lighter.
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
        <li>Where a system doesn&apos;t say, a field has its default: <C>Light</C>, the accent <C>(r: 0.0, g: 0.47, b: 0.84)</C>, no high contrast, no reduced motion, text scale 1. A server, or a program with no windows, gets these too.</li>
      </ul>
      <H2>Which systems give what</H2>
      <ul className={list}>
        <li><strong className="text-ink">Windows</strong> gives all five fields.</li>
        <li><strong className="text-ink">Linux</strong> gives the theme and reduced motion, from GTK&apos;s settings: the <C>GTK_THEME</C> variable and GTK&apos;s <C>settings.ini</C>. The desktop portal that GNOME and KDE fill is not read yet.</li>
        <li><strong className="text-ink">macOS</strong> gives the defaults for now.</li>
        <li>
          Under <C>kavach test</C>, the <C>Window</C> fake gives preferences of its own, never the machine&apos;s. See{" "}
          <Link href="/docs/errors/testing/">Testing</Link>.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.4 · desktop preferences" />
        <SrcRef file="docs/decisions/0155-desktop-preferences.md" label="decision 0155" />
        <SrcRef file="stdlib/window/desktop.kav" line={19} symbol="Preferences" />
        <SrcRef file="stdlib/window/desktop.kav" line={29} symbol="preferences" />
        <SrcRef file="runtime/process/src/desktop.rs" line={67} symbol="read" label="read from the system" />
        <SrcRef file="runtime/window/src/preferences.rs" line={35} symbol="look" label="PreferencesChanged" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/window-preferences-are-a-record.kav`} label="the record, tested" />
        <SrcRef file={`${TESTS}/window-preferences-are-in-range.kav`} label="in range, tested" />
        <SrcRef file={`${TESTS}/window-preferences-changed-is-an-event.kav`} label="the event, tested" />
        <SrcRef file={`${TESTS}/window-preferences-need-window.kav`} label="needs Window, tested" />
      </div>
    </>
  ),
};
