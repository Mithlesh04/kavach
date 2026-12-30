import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { specTables } from "@/lib/spec-tables";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { ModuleTable, Table } from "./spec-table";

// ---------- Windows › Windows for applications ----------
//
// Spec 14.22.3: where a window is, its size limits, its own title bar,
// the pointer's shape, monitors, dropped files, transparency, the native
// handle, owners, popups and modal windows. These programs open real
// windows, so their samples are .shown: the compiler checks them, and
// nothing runs them. The dropped-files sample runs: it makes its events
// by hand and opens no window.

const FILE = "14-standard-library/22-window/03-windows-for-applications.md";
const TESTS = "tests/conformance/14-standard-library";
const STD = "stdlib/window/window.kav";
const RT = "runtime/window/src";

/** The spec's tables in 14.22.3 whose header starts with `first`, as one table: its subsections each add rows. */
function Joined({ first, count }: { first: string; count: number }) {
  const tables = specTables(FILE, "14.22.3").filter((t) => t.header[0] === first);
  if (tables.length !== count) throw new Error(`spec 14.22.3: ${tables.length} tables start with ${first}, not ${count}`);
  return <Table header={tables[0].header} rows={tables.flatMap((t) => t.rows)} wrapFirst />;
}

/** Each `Edge`, and where a window is resized from: spec 14.22.3 names them, "North is the top". */
const EDGES = [
  ["North", "the top side"],
  ["South", "the bottom side"],
  ["East", "the right side"],
  ["West", "the left side"],
  ["NorthEast", "the top-right corner"],
  ["NorthWest", "the top-left corner"],
  ["SouthEast", "the bottom-right corner"],
  ["SouthWest", "the bottom-left corner"],
].map(([edge, from]) => [`\`Edge.${edge}\``, from, `\`win.start_resize(Edge.${edge})\``]);

const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const windowAppsDoc: LessonDoc = {
  lead: "Tools, editors and user interfaces want more say over their windows than a game: where a window is, how big it may get, its own title bar, the pointer's shape, the screens, dropped files, see-through windows, and menus and dialogs that belong to another window.",
  simple: <>A game fills one window and is happy. An app is pickier: it wants its window in a set place, never too small, maybe with its own title bar, and with small windows of its own, like a menu or a &quot;save changes?&quot; box. These are the knobs for that.</>,
  minutes: 8,
  before: ["standard-library/windows"],
  body: (
    <>
      <P>
        <C>window.open</C> takes more settings as named arguments, each with a default, so a game still writes{" "}
        <C>window.open(&quot;Swarm&quot;, 1280, 720)</C>. The window&apos;s methods change them later. Every one of them needs{" "}
        <C>Window</C>, as opening a window does. This editor opens at a set place and can&apos;t get smaller than 640 × 400:
      </P>
      <Ex name="window/app-window.shown" />
      <Note>
        These programs open real windows, so this site doesn&apos;t run them. The compiler checks each one, and the window
        under it shows what <C>kavach check</C> said.
      </Note>
      <H2>Every setting of window.open</H2>
      <Joined first="Named argument of `window.open`" count={4} />
      <P>A setting of the wrong type, or a name <C>open</C> doesn&apos;t take, is a compile error.</P>
      <H2>Size and position</H2>
      <Joined first="Method" count={2} />
      <ul className={list}>
        <li>Sizes and positions are in pixels, as <C>size()</C> is. Divide by <C>scale()</C> for points.</li>
        <li>The desktop&apos;s pixels count from the top-left corner of the main monitor. A monitor to its left or above it has negative positions.</li>
        <li>The system may give another size than <C>set_size</C> asks for, to fit the screen or the limits. Draw at the size the <C>Resized</C> event gives.</li>
        <li><C>Moved(x, y)</C> comes when the window moves: its outer top-left corner is now there. Like <C>Resized</C>, it comes without <C>listen_input()</C>.</li>
        <li><C>0</C> on a side of <C>set_min_size</C> or <C>set_max_size</C> removes that side&apos;s limit. A negative side, in <C>open</C> or in these methods, is a contract failure; given to <C>open</C>, it fails before any window opens.</li>
        <li><C>set_size</C> takes each side at least 1; less is a contract failure.</li>
        <li><strong className="text-ink">Wayland</strong> doesn&apos;t let a window know or choose where it is. There, <C>position()</C> gives <C>(0, 0)</C>, <C>set_position</C> and the <C>position</C> setting do nothing, and no <C>Moved</C> comes. <C>always_on_top</C> does nothing there either.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.3 · size and position" />
        <SrcRef file={STD} line={253} symbol="open" />
        <SrcRef file={STD} line={119} symbol="position" />
        <SrcRef file={`${RT}/settings.rs`} line={129} symbol="apply" />
        <SrcRef file={`${TESTS}/window-size-and-position-can-change.kav`} label="sizes, tested" />
        <SrcRef file={`${TESTS}/window-open-settings-are-named-and-typed.kav`} label="named settings, tested" />
        <SrcRef file={`${TESTS}/window-size-limits-are-not-negative.kav`} label="limits, tested" />
      </div>
      <H2>Borderless windows</H2>
      <P>
        A program that draws its own title bar opens a window with <C>decorated: false</C>: no title bar and no border
        from the system. When a person presses its title bar or a corner, the program asks the system to move or resize
        the window. <C>start_drag()</C> moves it with the pointer, and <C>start_resize(edge)</C> resizes it from{" "}
        <C>edge</C>, until the left button is let go:
      </P>
      <Ex name="window/title-bar.shown" />
      <ul className={list}>
        <li>Call them right after the left button&apos;s <C>MouseButton</C> event comes, while the button is down: the system follows the pointer from there. At another time, they may do nothing.</li>
        <li>While the system moves or resizes the window, <C>Moved</C> and <C>Resized</C> events come. On Windows, the other events wait meanwhile.</li>
        <li>A window resized this way keeps its <C>min_size</C> and <C>max_size</C>.</li>
        <li>A borderless window has no close button, so give the person a way out: here, the Escape key.</li>
        <li><strong className="text-ink">macOS</strong> can&apos;t resize a window this way: <C>start_resize</C> does nothing there. <strong className="text-ink">Wayland</strong> starts a drag only while the pointer is inside the window.</li>
      </ul>
      <P><C>Edge</C> names a side or a corner by the compass. North is the top:</P>
      <Table header={["`Edge`", "Resizes from", "Call"]} rows={EDGES} />
      <P>Moving a window is a change to the window, so it needs <C>Window</C>; <C>Input</C>, which reads the button press, doesn&apos;t cover it.</P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.3 · borderless windows" />
        <SrcRef file={STD} line={36} symbol="Edge" />
        <SrcRef file={STD} line={164} symbol="start_drag" />
        <SrcRef file={STD} line={170} symbol="start_resize" />
        <SrcRef file={`${RT}/settings.rs`} line={194} symbol="edge" />
        <SrcRef file={`${TESTS}/window-borderless-windows-can-get-a-border-back.kav`} label="borderless, tested" />
        <SrcRef file={`${TESTS}/window-edges-name-sides-and-corners.kav`} label="Edge, tested" />
        <SrcRef file={`${TESTS}/window-dragging-a-window-needs-window.kav`} label="needs Window, tested" />
      </div>
      <H2>Pointer shapes</H2>
      <P>
        <C>win.set_cursor(cursor)</C> sets the pointer&apos;s shape while it is over the window: an I-beam over text, a
        hand over a link, arrows on an edge that resizes. A window starts with <C>Default</C> and keeps a shape until it
        is set again. <C>win.cursor()</C> gives the shape last set, <C>Default</C> at first. <C>Cursor</C> is a union,
        named as CSS names its cursors:
      </P>
      <ModuleTable file={FILE} number="14.22.3" first="`Cursor`" heading="Pointer shapes" />
      <ul className={list}>
        <li>Each system draws its own shapes. A shape it doesn&apos;t have shows as the nearest it has.</li>
        <li><C>Hidden</C> only hides the pointer. Unlike <C>lock_cursor</C>, it doesn&apos;t keep the pointer in the window, so it needs no <C>Input</C>.</li>
      </ul>
      <P>A pointer&apos;s shape is something the window shows, not something it reads, so it needs <C>Window</C>, not <C>Input</C>:</P>
      <Ex name="window/cursor.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.3 · pointer shapes" />
        <SrcRef file={STD} line={40} symbol="Cursor" />
        <SrcRef file={STD} line={175} symbol="set_cursor" />
        <SrcRef file={STD} line={181} symbol="cursor" />
        <SrcRef file={`${RT}/settings.rs`} line={183} symbol="cursor" />
        <SrcRef file={`${TESTS}/window-cursor-shapes-are-named-as-in-css.kav`} label="Cursor, tested" />
        <SrcRef file={`${TESTS}/window-pointer-shape-changes-over-a-window.kav`} label="set_cursor, tested" />
      </div>
      <H2>Monitors</H2>
      <P>
        <C>window.monitors()</C> gives the screens connected to the machine, the main one first, so a program can place a
        window on one or size it to fit. It is a function of the module, not of a window, so a program can choose a
        screen before it opens a window. This one opens a window in the middle of the main screen&apos;s work area, the
        part the task bar leaves free:
      </P>
      <Ex name="window/monitors.shown" />
      <P><C>Monitor</C> is a record:</P>
      <ModuleTable file={FILE} number="14.22.3" first="Field" heading="Monitors" />
      <ul className={list}>
        <li>The list is read when <C>monitors()</C> is called. Call it again after a screen is connected or taken away, or the task bar is moved.</li>
        <li><C>work</C> lies inside the screen, in the desktop&apos;s pixels, as <C>x</C> and <C>y</C> are. Windows says where it is. On Linux and macOS it is the whole screen for now, so a program there leaves a margin at the edges.</li>
        <li><C>refresh_hz</C> is in hertz, as <C>60.0</C> or <C>59.94</C>, and <C>0.0</C> where the system doesn&apos;t say.</li>
        <li>Where the system shows no windows, as on a server with no screen, it gives <C>[]</C>.</li>
        <li><strong className="text-ink">Wayland</strong> names no main screen: there, <C>main</C> is <C>false</C> for each.</li>
        <li>Under <C>kavach test</C>, the fake window has two monitors, <C>&quot;Fake&quot;</C> and <C>&quot;Fake 2&quot;</C>, so a program&apos;s choice of screen is tested too. See <Link href="/docs/errors/testing/windows-in-tests/">Windows in tests</Link>.</li>
      </ul>
      <P>Listing the screens needs <C>Window</C>:</P>
      <Ex name="window/monitors.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.3 · monitors" />
        <SrcRef file={STD} line={50} symbol="Monitor" />
        <SrcRef file={STD} line={277} symbol="monitors" />
        <SrcRef file={`${RT}/monitors.rs`} line={26} symbol="read" />
        <SrcRef file="runtime/process/src/monitors.rs" line={25} symbol="work_areas" label="the work area" />
        <SrcRef file={`${TESTS}/window-monitors-are-listed-main-first.kav`} label="main first, tested" />
        <SrcRef file={`${TESTS}/window-monitors-need-window.kav`} label="needs Window, tested" />
        <SrcRef file={`${TESTS}/window-monitor-work-area-lies-inside-it.kav`} label="work area, tested" />
        <SrcRef file={`${TESTS}/window-monitor-refresh-rate-is-in-hertz.kav`} label="refresh rate, tested" />
      </div>
      <H2>Dropped files</H2>
      <P>A person can drag files from a file manager onto a window. Three events tell the program:</P>
      <ModuleTable file={FILE} number="14.22.3" first="`Event`" heading="Dropped files" />
      <P>This drop zone answers each event. The events are made by hand, so it runs here without a window:</P>
      <Ex name="window/dropped-files" />
      <P>In a real window, they come from <C>events()</C> with the rest:</P>
      <SpecCode file={FILE} number="14.22.3" text={"Event.FileHovered(_) => { highlight = true }"} />
      <ul className={list}>
        <li>They come without <C>listen_input()</C>: a person who drops a file gives it to the program, so it isn&apos;t a keystroke that <C>Input</C> guards.</li>
        <li>A drop gives paths, not the files&apos; bytes. Reading the file needs <C>Fs.read</C>, as any file does.</li>
        <li><C>path</C> is the file&apos;s full path, as the system gives it. Several files give one event each.</li>
        <li><C>x</C> and <C>y</C> say where on the window it was dropped, so a program with several drop zones knows which one.</li>
        <li>No <C>FileHoverEnded</C> comes after a drop.</li>
        <li><strong className="text-ink">Wayland</strong> gives no dropped files: none of these events come there.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.3 · dropped files" />
        <SrcRef file={STD} line={33} symbol="FileDropped" />
        <SrcRef file={`${RT}/events.rs`} line={260} symbol="DroppedFile" />
        <SrcRef file={`${TESTS}/window-dropped-files-are-events.kav`} label="drops, tested" />
      </div>
      <H2>Transparency</H2>
      <P>
        With <C>transparent: true</C>, what is behind the window shows through wherever its picture is not opaque. The
        picture comes from <Link href="/docs/standard-library/gpu-screens/">the GPU</Link>: each pixel&apos;s opacity is what{" "}
        <C>frame.clear(r, g, b, a)</C> cleared it to, and what was drawn over it. This overlay darkens what is behind it:
      </P>
      <Ex name="window/overlay.shown" />
      <ul className={list}>
        <li>Colors are taken as already multiplied by their opacity. A half-transparent red is <C>(0.5, 0.0, 0.0, 0.5)</C>, not <C>(1.0, 0.0, 0.0, 0.5)</C>.</li>
        <li>A rounded panel, a shadow or an overlay draws on a clear of opacity 0: <C>frame.clear(0.0, 0.0, 0.0, 0.0)</C>.</li>
        <li>It is chosen at <C>open</C> only: some systems choose a window&apos;s pixels when they make it.</li>
        <li>It needs a system that puts windows together: Windows, macOS, Wayland, and X11 with a compositor. Where there is none, or the GPU can&apos;t show opacity in a window, the window is opaque.</li>
        <li>A window with a title bar keeps the title bar opaque. A person&apos;s clicks still go to the window where it is transparent.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.3 · transparency" />
        <SrcRef file="runtime/gpu/src/draw.rs" line={168} symbol="alpha_mode" />
        <SrcRef file={`${TESTS}/window-transparent-windows-open-or-say-why.kav`} label="transparent, tested" />
        <SrcRef file={`${TESTS}/gpu-clear-takes-an-opacity.kav`} label="clear's opacity, tested" />
      </div>
      <H2>The native handle</H2>
      <P>
        <C>win.handle()</C> gives the system&apos;s own handle of the window, for{" "}
        <Link href="/docs/other-languages/calling-c/">native code</Link> that does what <C>std.window</C> doesn&apos;t: a web view or a video
        player inside the window, or a system menu. It needs <C>Window</C>:
      </P>
      <Ex name="window/handle.shown" />
      <P><C>NativeHandle</C> is a record of numbers, so any native code can take it:</P>
      <ModuleTable file={FILE} number="14.22.3" first="Field" heading="The native handle" />
      <ul className={list}>
        <li>The handle is the window&apos;s for as long as it is open. Native code must not use it after <C>close()</C>, nor close the window itself.</li>
        <li>What native code does with the window, <C>std.window</C> doesn&apos;t know: a program that changes the window behind its back gets the events the system gives.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.3 · the native handle" />
        <SrcRef file={STD} line={231} symbol="handle" />
        <SrcRef file={`${RT}/settings.rs`} line={261} symbol="handle_of" />
        <SrcRef file={`${TESTS}/window-native-handle-names-its-system.kav`} label="handle, tested" />
      </div>
      <H2>Owners, popups and modal windows</H2>
      <P>
        A dialog, a menu or a list that drops down belongs to another window, its owner. <C>owner:</C> names it,{" "}
        <C>popup: true</C> makes a menu, a list or a tooltip, and <C>modal: true</C> makes a dialog that must be answered
        first:
      </P>
      <Ex name="window/menu-and-dialog.shown" />
      <ul className={list}>
        <li><strong className="text-ink">Positions count from the owner.</strong> For a window with an owner, <C>position</C>, <C>position()</C> and <C>set_position</C> count from the top-left corner of the owner&apos;s inside, so a menu opens where its button is, wherever the owner is.</li>
        <li>Closing the owner closes the windows it owns, on every system: their <C>size()</C> is <C>(0, 0)</C> and they have no more events.</li>
        <li>A popup has no title bar or border; on Windows, it isn&apos;t in the task bar either. A popup may have no owner, as a tooltip of its own.</li>
        <li>On Windows, a modal window&apos;s owner takes no input while it is open, and takes input again when it closes. <C>modal: true</C> without an <C>owner</C> is a contract failure.</li>
        <li><strong className="text-ink">Windows</strong> keeps an owned window above its owner, hides it while its owner is minimized, and blocks the owner of a modal window: it is the one system that blocks it. <strong className="text-ink">X11</strong> places a popup where it is asked, above other windows; there an owned window that is not a popup is a separate window, and its owner is not blocked. On <strong className="text-ink">Wayland</strong> and <strong className="text-ink">macOS</strong>, each opens as a separate window, and Wayland places it where it chooses.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.3 · owners, popups, modal" />
        <SrcRef file={`${RT}/settings.rs`} line={211} symbol="owned" />
        <SrcRef file={`${RT}/inbox.rs`} line={100} symbol="remove_with_owned" />
        <SrcRef file={`${TESTS}/window-owned-windows-close-with-their-owner.kav`} label="owners, tested" />
        <SrcRef file={`${TESTS}/window-modal-needs-an-owner.kav`} label="modal, tested" />
      </div>
      <H2>Not yet</H2>
      <ul className={list}>
        <li>A child window, drawn inside another as one of its parts. Draw such a part into the window itself instead.</li>
        <li>A picture of the program&apos;s own as the pointer; letting clicks pass through a window&apos;s transparent parts.</li>
        <li>Text or pictures dragged from another program, and where the pointer is during a drag. Dragging files and text <em>out</em> of a window is <Link href="/docs/standard-library/windows/dragging-out-and-gestures/">Dragging out and gestures</Link>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`docs/spec/${FILE}`} label="spec 14.22.3 · windows for applications" />
        <SrcRef file="docs/decisions/0104-windows-through-winit.md" label="decision 0104" />
      </div>
    </>
  ),
};

export const coveredDoc: LessonDoc = {
  lead: "A Covered event says when the system stops showing a window, and when it shows it again, so a program can stop drawing what no one sees.",
  simple: <>When a window is hidden behind others or minimized, drawing it again and again wastes the battery. The system says so, and the program can rest until the window is seen again.</>,
  minutes: 3,
  before: ["standard-library/windows/windows-for-applications"],
  body: (
    <>
      <P>
        <C>Event.Covered(on: true)</C> comes when the system stops showing the window, and{" "}
        <C>Covered(on: false)</C> when it shows it again. Here the events are made by hand, so it runs without a window:
      </P>
      <Ex name="window/covered" />
      <ul className={list}>
        <li>It comes without <C>listen_input()</C>, as <C>Focused</C> does.</li>
        <li>When <C>Covered(on: false)</C> comes, draw again at once: the picture may be old, and the system may not ask with a <C>Redraw</C>.</li>
        <li>A <C>match</C> that lists every <C>Event</C> with no <C>_</C> arm needs one for <C>Covered</C> too. A program written for 1.0 that lists them all doesn&apos;t compile until it has one.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/22-window/10-covered-windows.md" label="spec 14.22.10 · covered windows" />
        <SrcRef file="docs/decisions/0330-covered-windows-on-wayland.md" label="decision 0330" />
      </div>
    </>
  ),
};

