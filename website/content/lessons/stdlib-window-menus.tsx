import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Windows › Menus ----------
//
// Spec 14.22.9: the system's menu bar (set_menu) and the menu a right
// click opens (show_menu), given as lists of MenuItem; picks come as
// Event.MenuChosen. A real menu waits for a person, so the program is
// .shown; the capability error is checked.

const FILE = "14-standard-library/22-window/09-menus.md";
const TESTS = "tests/conformance/14-standard-library";
const STD = "stdlib/window/menus.kav";
const RT = "runtime/window/src";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const menusDoc: LessonDoc = {
  lead: "win.set_menu(items) gives a window the system's menu bar, and win.show_menu(items, x, y) opens the system's menu where a person clicked. A pick comes as a MenuChosen event.",
  simple: <>Most desktop programs have a row of menus at the top: File, Edit, View. The system draws them, so they look like every other program&apos;s menus, and keys and screen readers work in them. Kavach lets a program ask for them as a list, and tells it what the person picked.</>,
  minutes: 4,
  before: ["standard-library/windows/windows-for-applications"],
  body: (
    <>
      <P>
        A notes window with a File and a View menu, and a small menu that opens on a right click. The menu is a list of{" "}
        <C>MenuItem</C>s, made from the program&apos;s state. When the person picks a line, its <C>id</C> comes as an
        event:
      </P>
      <Ex name="window/menus.shown" />
      <Note>
        This program opens a real window with real menus, so this site doesn&apos;t run it. The compiler checks it.
      </Note>
      <H2>The methods</H2>
      <P>Each is a method of the window from <C>std.window</C>, and each needs <C>Window</C>:</P>
      <ModuleTable file={FILE} number="14.22.9" first="Method" />
      <H2>The items</H2>
      <P><C>MenuItem</C> is a union of three kinds of line:</P>
      <ModuleTable file={FILE} number="14.22.9" first="`MenuItem`" />
      <H2>The pick</H2>
      <ModuleTable file={FILE} number="14.22.9" first="`Event`" />
      <ul className={list}>
        <li><strong className="text-ink">A pick is an event,</strong> not an answer. <C>show_menu</C> gives back at once, and the pick comes later among the window&apos;s events, as a pick from the bar does. A menu closed with no pick gives no event.</li>
        <li><C>MenuChosen</C> comes without <C>listen_input()</C>, as <C>FileDropped</C> does: the person gave the program a command.</li>
        <li><strong className="text-ink">The program keeps the menu&apos;s state.</strong> Picking a <C>checked</C> item doesn&apos;t change its check mark, and no pick enables or disables an item. The program calls <C>set_menu</C> again with the new values, as the sample does for Word wrap.</li>
        <li>Two items may share an <C>id</C>; both give the same <C>MenuChosen</C>.</li>
      </ul>
      <H2>Shortcuts and marked letters</H2>
      <ul className={list}>
        <li>A <strong className="text-ink">shortcut</strong> is modifiers and a key joined by <C>+</C>: <C>Ctrl+KeyS</C>, <C>Ctrl+Shift+KeyZ</C>, <C>F5</C>. The modifiers are <C>Ctrl</C>, <C>Shift</C>, <C>Alt</C> and <C>Meta</C> (the Windows key, or Command on a Mac), each at most once.</li>
        <li>The key is named by its place, as <C>Key</C> events name it: <C>KeyA</C> to <C>KeyZ</C>, <C>Digit0</C> to <C>Digit9</C>, <C>F1</C> to <C>F24</C>, and named keys such as <C>Enter</C>, <C>Escape</C>, <C>Delete</C> and <C>ArrowLeft</C>. So <C>Ctrl+S</C> is not a shortcut: it names no key&apos;s place.</li>
        <li>The menu shows the shortcut beside the label. Pressing it while the window has the keyboard gives the item&apos;s <C>MenuChosen</C>. A disabled item&apos;s shortcut gives nothing.</li>
        <li>An <C>&amp;</C> in a label marks the next letter: with Alt, or while the menu is open, that letter picks the line. <C>&amp;File</C> opens File with Alt+F. <C>&amp;&amp;</C> shows one <C>&amp;</C>.</li>
        <li>Every <C>Item</C> needs an <C>id</C> and a <C>label</C>, and every <C>Submenu</C> a <C>label</C>. An empty one, or a shortcut written any other way, breaks the method&apos;s contract, so it panics.</li>
      </ul>
      <H2>Menus need Window</H2>
      <P>A menu is part of the window, so a <C>pub</C> function that sets or opens one says <C>uses Window</C>:</P>
      <Ex name="window/menus-need-window.fails" />
      <H2>Where it works</H2>
      <ul className={list}>
        <li><strong className="text-ink">Windows</strong> has them, through the system&apos;s own menus (decision 0207). A shortcut&apos;s key going down doesn&apos;t come as a <C>Key</C> event, as with any shortcut a Windows menu takes; its key going up does. While a menu opened by <C>show_menu</C> is open, the window&apos;s events wait, and come after it closes.</li>
        <li><strong className="text-ink">Linux</strong> and <strong className="text-ink">macOS</strong> have none yet: both methods fail with <C>WindowError.Unavailable</C>, so a program draws its own menus there, in a <Link href="/docs/standard-library/windows/windows-for-applications/">popup window</Link>.</li>
        <li>A menu bar takes its height from the inside of the window, so a <C>Resized</C> event may come. <C>show_menu</C> with no items shows nothing, and so does a <C>Separator</C> on the bar itself. On a closed window, both methods do nothing.</li>
        <li>
          Under <C>kavach test</C>, the fake window takes both and shows nothing; the contracts are still checked.{" "}
          <C>MenuChosen</C> comes only when a <C>test</C> block scripts it. See{" "}
          <Link href="/docs/errors/testing/windows-in-tests/">Windows in tests</Link>.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.9 · menus" />
        <SrcRef file="docs/decisions/0207-menus-by-hand.md" label="decision 0207" />
        <SrcRef file={STD} line={17} symbol="pub type MenuItem" />
        <SrcRef file={STD} line={24} symbol="pub fn set_menu" />
        <SrcRef file={STD} line={33} symbol="pub fn show_menu" />
        <SrcRef file={STD} line={62} symbol="fn is_shortcut" label="shortcuts checked" />
        <SrcRef file={`${RT}/menus_windows.rs`} line={63} symbol="set_bar" label="the menu bar on Windows" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/window-menus-reach-the-system.kav`} label="reach the system, tested" />
        <SrcRef file={`${TESTS}/window-menu-shortcut-is-checked.kav`} label="shortcuts, tested" />
        <SrcRef file={`${TESTS}/window-menus-fake-shows-nothing.kav`} label="the fake, tested" />
        <SrcRef file={`${TESTS}/window-menus-need-window.kav`} label="needs Window, tested" />
      </div>
      <Note>
        Not yet: icons in items, groups of radio items, the system&apos;s own items (Copy, Paste, the macOS application
        menu), and menus on Linux and macOS.
      </Note>
    </>
  ),
};
