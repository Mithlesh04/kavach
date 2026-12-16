import Link from "next/link";
import { C } from "@/components/inline-code";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P, SpecCode } from "./parts";
import { Limits } from "./limits";
import { ModuleTable } from "./spec-table";
import { SrcRef } from "@/components/src-ref";

// ---------- The Terminal ----------

export const termDoc: LessonDoc = {
  lead: "std.term colors and styles text, draws progress bars, and asks questions. It turns its colors off by itself when output isn't a terminal.",
  simple: <><C>std.term</C> makes what a program prints easier to read: red for an error, green for done, a bar that fills up as a job goes on. When the output goes to a file instead, it leaves the colors out, so the file stays clean.</>,
  minutes: 4,
  before: ["basics/output", "basics/user-input"],
  body: (
    <>
      <Ex name="term/colors" />
      <P>
        In a terminal, <C>error:</C> is red and <C>done</C> green and bold. The output above has no colors because
        this page captured it through a pipe, not a terminal, and <C>std.term</C> never writes color codes there: log
        files and pipes stay clean. Setting the environment variable <C>NO_COLOR</C> turns colors off too.
      </P>
      <H2>Progress bars</H2>
      <Ex name="term/progress" />
      <P>
        In a terminal, the bar is drawn on one line and updated as the job goes on:{" "}
        <C>[############--------]  60%  6/10</C>. Outside one, as here, it prints nothing, so a log or a pipe gets no
        half-drawn lines. A bar with a <C>total</C> of 0 prints nothing either: there is no job to show.
      </P>
      <ModuleTable file="13-term.md" number="14.13" first="Function or method" heading="Progress bars" />
      <P>
        Steps past <C>total</C> leave the bar full. A step below 0 is a mistake in the program: it breaks{" "}
        <C>step</C>&apos;s <C>require</C>, and the program stops:
      </P>
      <Ex name="term/step-negative.panics" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/term/term.kav" line={155} symbol="pub fn step" />
        <SrcRef file="stdlib/term/term.kav" line={218} symbol="pub fn progress" />
      </div>
    </>
  ),
};

export const colorsDoc: LessonDoc = {
  lead: "Each color or style function takes text and gives it back colored. They nest: an inner style ends only itself.",
  simple: <>Like coloured pens: write a sentence in red, switch to green for one word, and the rest of the sentence goes back to red. Each style covers only its own text.</>,
  minutes: 2,
  body: (
    <>
      <Ex name="term/colors" />
      <ModuleTable file="13-term.md" number="14.13" first="Function" heading="" />
      <P>In <C>term.red(&quot;a&quot; + term.green(&quot;b&quot;) + &quot;c&quot;)</C>, <C>c</C> is red again: each function resets only its own style.</P>
      <H2>Any color, and backgrounds</H2>
      <P>
        <C>term.style(s, fg:, bg:)</C> takes a <C>Color</C> for the text, the background, or both: <C>Black</C>,{" "}
        <C>Red</C>, <C>Green</C>, <C>Yellow</C>, <C>Blue</C>, <C>Magenta</C>, <C>Cyan</C>, <C>White</C> or <C>Gray</C>.
        Background colors come only from <C>style</C>. Through a pipe, as here, it too gives the text unchanged:
      </P>
      <Ex name="term/style" />
      <P>
        Old Windows consoles show colors too: <C>kavach</C> and every program it builds turn on the console&apos;s
        virtual terminal mode when they start. Where the console can&apos;t (its legacy mode), colors are off.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="stdlib/term/term.kav" line={99} symbol="pub type Color" />
        <SrcRef file="stdlib/term/term.kav" line={138} symbol="pub fn style" />
        <SrcRef file="runtime/native/src/rt_console.rs" line={34} symbol="fn turn_on" label="virtual terminal mode" />
        <SrcRef file="tests/conformance/14-standard-library/term-style-is-plain-when-not-a-terminal.kav" label="tested" />
      </div>
    </>
  ),
};

export const promptsDoc: LessonDoc = {
  lead: "term.prompt, prompt_int, confirm and choose ask the user a question and give a typed answer.",
  simple: <>The program asks a question and waits for the person to answer, like a shop assistant asking &quot;Anything else?&quot;. When it asks for a number, you get a number back, not just letters.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="term/confirm" />
      <ModuleTable file="13-term.md" number="14.13" first="Function" heading="Prompts" />
      <P>
        Prompts read standard input whether or not it is a terminal, so a script can answer them through a pipe, as
        this page did. See <Link href="/docs/basics/user-input/">User Input</Link> for names, numbers and passwords.
      </P>
    </>
  ),
};

// ---------- Random Numbers ----------

export const randomDoc: LessonDoc = {
  lead: "std.random gives random whole numbers, picks and shuffles. Its numbers are safe for passwords and keys, unless a block asks for repeatable ones from a seed.",
  simple: <>Like rolling dice or shuffling a deck of cards, inside the program. The results are hard enough to guess that you can use them for passwords.</>,
  minutes: 3,
  before: ["functions/functions"],
  body: (
    <>
      <Ex name="random/dice" />
      <P>
        <C>random.int(1, 7)</C> gives 1 to 6: the end is left out, as in <C>1..7</C>. The program checks its own rolls,
        because random output can&apos;t be written down in advance.
      </P>
      <Ex name="random/pick" />
      <ModuleTable file="15-random.md" number="14.15" first="Function" />
      <Note>
        Every function needs <C>uses Random</C>. Under <C>kavach test</C>, random numbers come from the test
        run&apos;s seed instead, so a failing run can be repeated exactly.
      </Note>
      <H2>Seeded</H2>
      <P>
        <C>random.seeded(seed) {"{ … }"}</C> runs its block with every <C>std.random</C> function drawing from{" "}
        <C>seed</C> instead of the system. The same seed gives the same numbers, on every machine and in every version
        of Kavach: for simulations, generated worlds and games whose players must all see the same thing.
      </P>
      <Ex name="random/seeded" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>These numbers are not safe for keys, tokens or passwords: anyone who knows the seed knows the numbers.</li>
        <li><C>uses Random</C> is still needed. Under <C>kavach test</C>, the seed wins over the test run&apos;s.</li>
        <li>Seeds nest: an inner <C>seeded</C> block draws from its own seed, and the outer one goes on where it left off.</li>
        <li>The seed belongs to the task running the block. A task spawned inside it draws from the system, since tasks may take turns in different orders on different machines. For numbers that repeat across tasks, give each task a <Link href="/docs/standard-library/random-numbers/keys/">key</Link>.</li>
        <li>The numbers come from xoshiro256**, its state made from the seed by SplitMix64, as their published versions make it.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/15-random.md" label="spec 14.15 · seeded" />
        <SrcRef file="tests/conformance/14-standard-library/a-seed-gives-the-same-numbers.kav" label="tested" />
      </div>
      <H2>Limits and sizes</H2>
      <Limits id="random" />
    </>
  ),
};

// ---------- Clipboard ----------

export const clipboardDoc: LessonDoc = {
  lead: "std.clipboard reads and writes the system clipboard: text, pictures and HTML, and reads the files a person copied. What a person copied can be private, so it needs the capability Clipboard.",
  simple: <>The clipboard is the invisible note that copy and paste use. A program may read or replace that note only when it says so, because people copy passwords and messages too.</>,
  minutes: 2,
  before: ["agents/capabilities"],
  body: (
    <>
      <SpecCode file="14-standard-library/17-clipboard.md" number="14.17" name="main.kav" />
      <ModuleTable file="17-clipboard.md" number="14.17" first="Function" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>ClipboardError</C> is <C>Empty</C>, or <C>Unavailable(reason)</C> on a machine with no clipboard: a server, a container, a terminal with no desktop.</li>
        <li>On Linux with X11, text, HTML or a picture a program writes stays on the clipboard only while the program runs; a clipboard manager, which most desktops have, keeps it after.</li>
        <li>Writing a list of files, and other kinds of content, are an open question.</li>
      </ul>
      <H2>Pictures</H2>
      <P>
        <C>clipboard.read_image()</C> gives the clipboard&apos;s picture as a{" "}
        <Link href="/docs/standard-library/images/">std.image</Link> <C>Image</C>, or <C>none</C> when it holds no
        picture, and <C>clipboard.write_image(img)</C> puts one there. The clipboard holds one thing at a time:
        writing a picture replaces the text, and writing text replaces the picture.
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A picture&apos;s pixels are four <C>UInt8</C>s each, red, green, blue and opacity, row by row from the top, as everywhere in <C>std.image</C>.</li>
        <li>The system&apos;s own format, PNG, BMP or TIFF, is converted on the way in and out.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/decisions/0176-clipboard-images.md" label="decision 0176" />
        <SrcRef file="stdlib/clipboard/clipboard.kav" line={17} symbol="pub fn read_image" />
        <SrcRef file="stdlib/clipboard/clipboard.kav" line={27} symbol="pub fn write_image" />
        <SrcRef file="runtime/core/src/clipboard.rs" line={72} symbol="pub fn read_image" label="the system clipboard" />
      </div>
      <H2>HTML and files</H2>
      <P>
        HTML is copied with a plain-text twin. A program that pastes HTML, such as a word processor or a mail editor,
        takes <C>html</C>; one that pastes only text takes <C>text</C>, which <C>read_text</C> gives too. This sample
        changes the real clipboard, so this page shows it without running it:
      </P>
      <Ex name="clipboard/html.shown" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>read_html</C> gives the HTML as the system holds it. Windows and Linux give back what was written; macOS wraps it in a whole document (<C>&lt;html&gt;</C>, <C>&lt;head&gt;</C>, <C>&lt;body&gt;</C>), and HTML another program copied may be either. Empty HTML reads as <C>none</C>.</li>
        <li><C>read_files</C> gives the full path of each file a file manager copied, in the order they were copied. An empty list reads as <C>none</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/17-clipboard.md" line={41} label="spec 14.17 · HTML and files" />
        <SrcRef file="stdlib/clipboard/clipboard.kav" line={32} symbol="pub fn read_html" />
        <SrcRef file="stdlib/clipboard/clipboard.kav" line={38} symbol="pub fn read_files" />
        <SrcRef file="tests/conformance/11-testing/clipboard-fake-holds-html.kav" label="HTML in the fake, tested" />
      </div>
      <H2>It needs Clipboard</H2>
      <P>A function that reads or writes the clipboard says so in its <C>uses</C>, or it doesn&apos;t compile:</P>
      <Ex name="clipboard/needs.fails" />
      <H2>In tests</H2>
      <P>
        Under <C>kavach test</C>, in generated tests and <C>test</C> blocks alike, the clipboard is a fake in memory
        that starts empty, so a test never reads or changes the real one. Empty text is text too: after{" "}
        <C>write_text(&quot;&quot;)</C>, <C>read_text</C> gives <C>&quot;&quot;</C>, not <C>Empty</C>:
      </P>
      <Ex name="clipboard/copy.test" />
      <P>
        The fake holds text, a picture, or HTML with its text, as the real one does. It never holds files, as nothing
        in Kavach writes them, so <C>read_files</C> gives <C>none</C> there. A picture:
      </P>
      <Ex name="clipboard/picture.test" />
    </>
  ),
};

// ---------- Devices ----------

export const devicesDoc: LessonDoc = {
  lead: "std.devices talks to devices on a cable. Serial ports come first: boards, sensors and modems on USB or RS-232. They need the capability Serial.",
  simple: <>A serial port is a cable that sends a device one letter after another, like a very fast telegraph. Kavach lets a program talk to a board or a sensor this way, but only a program that says it will.</>,
  minutes: 3,
  before: ["standard-library/bytes"],
  body: (
    <>
      <SpecCode file="14-standard-library/18-devices.md" number="14.18" name="main.kav" />
      <P>
        It lists the ports, opens one at 115,200 bits a second, sends <C>ping</C> and prints the answer. A port is
        named as the system names it: <C>COM3</C> on Windows, <C>/dev/ttyUSB0</C> on Linux.
      </P>
      <ModuleTable file="18-devices.md" number="14.18" first="Function or method" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A port runs with 8 data bits, no parity and 1 stop bit, the setting most devices use.</li>
        <li><C>read</C> waits at most a second for the first byte, and gives empty <C>Bytes</C> when none came. While it waits, the task keeps its turn.</li>
        <li>Each kind of device has a capability of its own, so a function&apos;s signature shows what it can reach, and an agent gets one only when a person approves it.</li>
      </ul>
      <H2>When a port isn&apos;t there</H2>
      <P>
        <C>DeviceError</C> is <C>NotFound(path)</C>, <C>Denied(path)</C> (another program has the port, or the user
        may not open it) or <C>Failed(path, reason)</C>:
      </P>
      <Ex name="devices/not-found" />
      <P>
        A baud rate must be a whole number above 0, and a file or a folder isn&apos;t a port. Both fail before
        anything is opened, with the same words on every system. On Linux and macOS a rate of 0 would hang the line up
        instead of setting a speed. Both are error values, not contracts, so a <C>0</C> written in the code compiles
        and fails when the call runs:
      </P>
      <Ex name="devices/refused" />
      <P><C>port.read(0)</C> gives empty <C>Bytes</C> at once, without waiting; a negative count counts as 0.</P>
      <H2>It needs Serial</H2>
      <P>A function that reaches a port says so in its <C>uses</C>, or it doesn&apos;t compile:</P>
      <Ex name="devices/needs.fails" />
      <Note>
        A <C>test</C> block never reaches a real port: no serial port is connected there, so{" "}
        <C>devices.serial_ports()</C> gives <C>[]</C> and <C>open_serial</C> fails with <C>NotFound</C>. See{" "}
        <Link href="/docs/errors/testing/test-blocks/#devices-are-always-fake">Devices are always fake</Link>.
      </Note>
    </>
  ),
};

// ---------- Regex ----------

export const regexDoc: LessonDoc = {
  lead: "A regular expression is a pattern that text can match. regex.new makes one; its methods find, capture, replace and split.",
  simple: <>A pattern is a description of what you look for, such as &quot;four digits, a dash, then two digits&quot;. Instead of searching for one exact word, you find every piece of text that fits the description.</>,
  minutes: 5,
  before: ["basics/strings"],
  body: (
    <>
      <Ex name="regex/match" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Write patterns in plain quotes: text in quotes is exactly what is written, so <C>\d</C> needs no extra backslash.</li>
        <li><C>(?&lt;year&gt;…)</C> is a named group; <C>named_captures</C> gives each one by name.</li>
      </ul>
      <H2>Find, split, replace</H2>
      <Ex name="regex/find" />
      <P>Empty text has no match to cut at, so <C>split</C> gives one empty part, <C>[&quot;&quot;]</C>, as a string&apos;s <C>split</C> does.</P>
      <P>A pattern may match no characters. Here <C>x*</C> matches the empty place before the <C>a</C> and the one after the <C>b</C>; <C>x+</C> asks for at least one:</P>
      <Ex name="regex/empty-match" />
      <Ex name="regex/replace" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>In the replacement, <C>${"{year}"}</C> and <C>$1</C> insert a group: in quotes, <C>{"{…}"}</C> is these characters, not a value filled in.</li>
        <li><C>$$</C> writes one <C>$</C>, so <C>$$$1</C> is a dollar sign, then group 1.</li>
        <li><C>replace_all</C> builds its result in one walk over the matches, so inserting groups costs no more than plain text: the time grows with the text&apos;s length only, on both engines.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/08-regex.md" line={37} label="spec 14.8 · one walk" />
        <SrcRef file="tests/conformance/14-standard-library/regex-replace-all-with-groups-is-linear.kav" label="linear, tested" />
        <SrcRef file="tests/conformance/14-standard-library/regex-replacement-writes-a-dollar-as-two.kav" label="$$, tested" />
      </div>
      <H2>Letters in every script</H2>
      <P>
        <C>{"\\p{L}"}</C> is any letter and <C>{"\\p{N}"}</C> any number, in every script. <C>{"\\P{L}"}</C> is anything
        but a letter. Both engines take them, so a tokenizer&apos;s pattern can be written as it is published:
      </P>
      <Ex name="regex/letters" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>GPT-2&apos;s pattern needs <C>{"(?!\\S)"}</C>, a lookahead, so it runs on <C>regex.advanced</C>.</li>
        <li>The advanced engine counts its work for each search on its own. <C>find_all</C>, <C>replace_all</C> and <C>split</C> start a new count after each match, so a pattern that matches almost everywhere runs over text of any length.</li>
        <li>One very long match can still give up: GPT-2&apos;s pattern does on a run of a million spaces. For text from outside, split with <C>regex.new</C>, leave out <C>{"\\s+(?!\\S)|"}</C>, and give a run of spaces&apos; last character to what follows yourself.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/08-regex.md" line={21} symbol="Unicode property classes" label="spec 14.8 · property classes" />
        <SrcRef file="docs/spec/14-standard-library/08-regex.md" line={56} symbol="counted for each search" label="spec 14.8 · work per search" />
        <SrcRef file="runtime/core/src/regex.rs" line={14} symbol="BACKTRACK_LIMIT" label="the advanced engine's limit" />
        <SrcRef file="tests/conformance/14-standard-library/regex-unicode-property-classes.kav" label="property classes, tested" />
        <SrcRef file="tests/conformance/14-standard-library/advanced-regex-splits-like-a-tokenizer.kav" label="tokenizers, tested" />
        <SrcRef file="tests/conformance/14-standard-library/advanced-regex-counts-work-per-search.kav" label="work per search, tested" />
      </div>
      <H2>A pattern that is wrong</H2>
      <P>
        A pattern written in quotes, or a <C>const</C> set to one, is checked while compiling. A bad one is a compile
        error, not a failure when the program runs:
      </P>
      <Ex name="regex/bad-literal.fails" />
      <P>
        A pattern that comes from outside, from a file or a person, is checked when the program runs.{" "}
        <C>regex.new</C> fails with a <C>RegexError</C>. It has one case, <C>BadPattern(at)</C>: the pattern
        can&apos;t be read, or uses what its engine doesn&apos;t have. <C>at</C> is the character position where the
        fault is found, here the <C>(</C> that is never closed:
      </P>
      <Ex name="regex/bad" />
      <SrcRef file="docs/spec/14-standard-library/08-regex.md" line={42} symbol="pub type RegexError" label="spec 14.8 · RegexError" />
      <H2>Every method</H2>
      <ModuleTable file="08-regex.md" number="14.8" first="Method" />
      <Note>
        <C>regex.new</C> matches in time proportional to the text, whatever the pattern, so text from users can&apos;t
        make it hang. <C>regex.advanced</C> also allows lookaround and backreferences, and gives up after a fixed
        amount of work in one search.
      </Note>
    </>
  ),
};
