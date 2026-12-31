import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { fileFigure, specTables } from "@/lib/spec-tables";
import { Ex, H2, Note, P } from "./parts";
import { ModuleTable, Table } from "./spec-table";

// ---------- Time ----------

const CONFORMANCE_14 = "tests/conformance/14-standard-library";
/** The spec's table of where each system's zone rules come from. */
const zoneSources = () => {
  const t = specTables("14-standard-library/04-time.md", "14.4").find((x) => x.header[0] === "System");
  if (!t) throw new Error("spec 14.4: no table of where the zone rules come from");
  return t;
};
/** The spec's table of where the machine's own zone comes from, on each system. */
const localSources = () => {
  const t = specTables("14-standard-library/04-time.md", "14.4").find((x) => x.header[1] === "Where the zone comes from");
  if (!t) throw new Error("spec 14.4: no table of where the machine's zone comes from");
  return t;
};

/** How far from 1970 a zone's `at` and `iso` take a moment, as their contract says. */
const zoneRange = () => fileFigure("stdlib/time/time.kav", /pub fn iso\(self, ms: Int\) -> String\s+require ms >= -([\d_]+) and/);

export const timeDoc: LessonDoc = {
  lead: "std.time tells the time, measures how long something takes, waits, repeats work at an interval, works with dates and time zones, and reads and writes times as text.",
  simple: <>A watch, a stopwatch and a calendar in one: read the time, measure how long a job took, wait a moment, work out the date a month from now, see what the clocks show in another city, or read a date and time out of a line of text.</>,
  minutes: 8,
  before: ["basics/for-loop"],
  body: (
    <>
      <Ex name="time/measure" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>time.now_ms()</C> is the time of day, in milliseconds since 1970. The clock can be changed, so don&apos;t measure with it.</li>
        <li><C>time.monotonic_ms()</C> never goes back: subtract two readings to measure a duration.</li>
      </ul>
      <H2>Frame timing</H2>
      <P>
        A game times each frame in nanoseconds. <C>time.monotonic_ns()</C> reads the clock that never jumps, and{" "}
        <C>time.sleep_ns(ns)</C> waits as precisely as the machine can: the system sleeps until a millisecond before,
        and the program spins out the rest. Neither needs a capability:
      </P>
      <Ex name="time/frame-ns" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          <C>monotonic_ns</C> counts true nanoseconds on processors with a counter that runs at one rate and stays in
          step across cores, as x86-64 processors with an invariant time-stamp counter do. A read then costs a few
          nanoseconds in native code, cheap enough to time each request of a server. The first read measures the
          counter against the system&apos;s clock, which takes about 10 ms.
        </li>
        <li>Elsewhere, and in <C>kavach run</C>, it reads the system&apos;s clock: about 30 ns a read, in steps of 100 ns on Windows.</li>
        <li>Either way it never goes back, and <C>sleep_ns</C> waits on the same clock, so a wait it times is never short.</li>
        <li>In a test with a <Link href="#the-clock-in-tests">frozen clock</Link>, <C>monotonic_ns</C> is <C>monotonic_ms</C> times 1,000,000, and <C>sleep_ns</C> moves the clock on by whole milliseconds, rounded up.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/04-time.md" line={122} label="spec 14.4 · monotonic_ns" />
        <SrcRef file="runtime/core/src/fine_clock.rs" line={20} symbol="monotonic_ns" label="the counter" />
        <SrcRef file="tests/conformance/14-standard-library/time-monotonic-ns-never-goes-back.kav" label="never back, tested" />
      </div>
      <H2>Every few moments</H2>
      <Ex name="time/every" />
      <P>Each round starts 100 ms after the one before. A round that takes longer makes the next start at once: rounds are never skipped or doubled.</P>
      <H2>Durations</H2>
      <Ex name="time/durations" />
      <ModuleTable file="04-time.md" number="14.4" first="Written" />
      <P>
        A <C>Duration</C> is a number of milliseconds, so <C>1.days</C> is always exactly 24 hours: daylight saving and
        time zones don&apos;t change it. There is no <C>.months</C>, because months differ in length: for those, use
        a date&apos;s <C>add_months</C>, below. Writing one is refused, with what to write instead:
      </P>
      <Ex name="time/months.fails" />
      <P>
        Durations add, subtract, scale by a whole number and compare, like numbers: <C>Duration</C> is <C>Add</C>,{" "}
        <C>Sub</C>, <C>Mul&lt;Int&gt;</C> and <C>Comparable</C> (see{" "}
        <Link href="/docs/types/operators-for-your-types/">Operators for Your Types</Link>). A difference is below 0
        when the second is longer, and every duration stays within about 31,700 years, so none overflows:
      </P>
      <Ex name="time/duration-math" />
      <P>
        A duration past those limits breaks the <C>require</C> of its arithmetic, a panic:
      </P>
      <Ex name="time/duration-far.panics" />
      <P>
        When the numbers are known while compiling, it is a compile error, and so is a unit whose milliseconds
        don&apos;t fit in an <C>Int</C>, such as <C>200_000_000_000_000.days</C>:
      </P>
      <Ex name="time/duration-known.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/04-time.md" line={59} label="spec 14.4 · known durations" />
        <SrcRef file="tests/conformance/14-standard-library/durations-add-and-compare.kav" label="tested" />
      </div>
      <H2>Every function</H2>
      <ModuleTable file="04-time.md" number="14.4" first="Function" />
      <Note>
        Reading the clock needs no capability: it changes nothing outside the program. Waiting, with{" "}
        <C>sleep</C>, <C>every_ms</C> or a timer, needs <C>Clock</C>. In the tests <C>kavach test</C> writes for
        you, a fake clock makes reading the time, <C>sleep</C>, <C>after</C> and each round of <C>every</C> instant
        and the same every time. A <C>test</C> block sets one with <C>time.freeze</C>, below.
      </Note>
      <H2>When the clock changes</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          Waits (<C>sleep</C>, <C>every</C>, <C>after</C>, timeouts) and <C>monotonic_ms</C> use the system&apos;s
          clock that never jumps, as Rust, Go, Java and Python do: changing the clock or the time zone doesn&apos;t
          move them.
        </li>
        <li>Whether time the machine slept counts is the system&apos;s own rule: it doesn&apos;t on Linux and macOS, and it does on Windows.</li>
        <li>
          There is no wait until a time of day, and no cron schedule. A job at 09:00 every day belongs to the
          system&apos;s scheduler (cron, systemd timers, Task Scheduler), which starts the program.
        </li>
      </ul>
      <H2>The clock in tests</H2>
      <P>
        A <C>test</C> block that needs a date calls <C>time.freeze(ms)</C>. From then on the clock is fake:{" "}
        <C>now_ms</C> gives <C>ms</C>, and <C>sleep</C> moves it on at once, so 30 days pass in no time:
      </P>
      <Ex name="time/freeze.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          The machine&apos;s zone is <C>UTC</C> on a frozen clock. <C>time.freeze(ms, zone: z)</C> puts the machine in
          the zone <C>z</C> instead: see <Link href="#today-here-and-elsewhere">Today, here and elsewhere</Link>.
        </li>
        <li>
          Calling it again jumps the clock forward or back, as when a person changes the machine&apos;s clock.{" "}
          <C>monotonic_ms</C> doesn&apos;t jump: it counts only what the test slept.
        </li>
        <li>The tests <C>kavach test</C> writes for you, and every <C>example</C>, need no call: their clock is already frozen at 2026-01-01 00:00 UTC. That is the moment the example above starts its trial.</li>
        <li>Anywhere but directly in a <C>test</C> block, it is an error:</li>
      </ul>
      <Ex name="time/freeze-outside.fails" />
      <H2>Dates</H2>
      <ModuleTable file="04-time.md" number="14.4" first="Type" />
      <Ex name="time/dates" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong className="text-ink">Months are 1 to 12</strong>, never from 0 as in JavaScript.</li>
        <li><strong className="text-ink">A month too short for the day gives its last day:</strong> January 31 and one month is February 29 in 2024, a leap year, and February 28 in 2026.</li>
        <li><strong className="text-ink">Every year uses the Gregorian calendar:</strong> 1900 is not a leap year, 2000 is.</li>
        <li><strong className="text-ink">A date that can&apos;t exist is refused.</strong> <C>parse_date</C> fails with <C>Invalid</C>, and making one stops the program, or is a compile error when its numbers are known. February has no 30th:</li>
      </ul>
      <Ex name="time/impossible.panics" />
      <P>
        Dates, times of day and date-times have an order: the earlier is the smaller. So <C>&lt;</C> and the other
        comparisons, <C>sort</C>, <C>min</C>, <C>max</C> and <C>sort_by</C> take them:
      </P>
      <Ex name="time/date-order" />
      <P>
        A <C>DateTime</C> compares as written, date first, then the time of day, since it has no zone. To order
        moments in different zones, compare the moments: <C>zone.moment(dt)</C>.
      </P>
      <SrcRef file="docs/spec/14-standard-library/04-time.md" line={104} symbol="**Order**" label="spec 14.4 · order" />
      <P>
        A <C>DateTime</C> has no time zone: it is what a calendar and a wall clock show. A moment, milliseconds since
        1970 as <C>now_ms</C> gives it, is another thing, so the two can&apos;t be mixed by accident.{" "}
        <C>time.utc(ms)</C> turns a moment into its <C>DateTime</C> in UTC, and <C>dt.utc_ms()</C> back. A named time
        zone, below, does the same for any place.
      </P>
      <ModuleTable file="04-time.md" number="14.4" first="Function or method" heading="Dates and times of day" />
      <H2>Today, here and elsewhere</H2>
      <P>
        At 02:00 in Tokyo it is still yesterday in UTC. <C>time.today()</C> gives the date where the program runs, as
        the clocks in <Link href="#the-machine-s-zone">the machine&apos;s zone</Link> show it. <C>time.now()</C> is in
        UTC, whatever zone the machine is set to. So the two can be one day apart:
      </P>
      <Ex name="time/today-zone.test" />
      <Table
        wrapFirst
        header={["You want", "Write", "In the first test above"]}
        rows={[
          ["The date where the program runs", "`time.today()`", "`2026-01-01`"],
          ["The date in UTC", "`time.now().date`", "`2025-12-31`"],
          ["The date in a place you name", "`tokyo.at(time.now_ms()).date`", "`2026-01-01`"],
          ["The date and time of day where the program runs", "`time.local_zone().at(time.now_ms())`", "2026-01-01, 02:00"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>now()</C> stays in UTC because a <C>DateTime</C> has no zone: kept in a file or read on another machine, a local one would mean another moment.</li>
        <li>A server is often set to UTC. When its users are elsewhere, use the zone of each user.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/04-time.md" label="spec 14.4 · today, here and elsewhere" />
        <SrcRef file="docs/decisions/0297-today-is-the-local-date.md" label="decision 0297" />
        <SrcRef file={`${CONFORMANCE_14}/time-today-is-the-local-date.kav`} label="tested" />
      </div>
      <H2>Time zones</H2>
      <P>
        A <C>Zone</C> is a named time zone, such as <C>Asia/Tokyo</C> or <C>America/New_York</C>: what the clocks
        there show at each moment, daylight saving time included. Like reading the clock, it needs no capability.
        One moment, in three places:
      </P>
      <Ex name="time/zones" />
      <ModuleTable file="04-time.md" number="14.4" first="Function or method" heading="Time zones" />
      <P>
        When daylight saving time starts, the clocks skip an hour, so some times of day never happen there.{" "}
        <C>z.moment(dt)</C> moves a skipped time later by the gap, as iCalendar, Java and JavaScript&apos;s Temporal
        do. To choose otherwise, match on <C>z.resolve(dt)</C>:
      </P>
      <Ex name="time/zone-skipped" />
      <P>When it ends, the clocks go back, so some times happen twice. <C>z.moment(dt)</C> takes the first:</P>
      <Ex name="time/zone-repeated" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          <strong className="text-ink">A program names the zone it means</strong>, so it runs the same on every
          machine. To show times as the person&apos;s own clocks show them, ask for{" "}
          <Link href="#the-machine-s-zone">the machine&apos;s zone</Link>.
        </li>
        <li>An unknown name fails with <C>UnknownZone</C>, and <C>time.zone_offset</C> gives <C>none</C>:</li>
      </ul>
      <Ex name="time/zone-unknown" />
      <H2>The machine&apos;s zone</H2>
      <P>
        <C>time.local_zone()</C> gives the <C>Zone</C> the machine is set to, for a program that shows times to a
        person. Like <C>time.zone</C>, it needs no capability. The zone differs from machine to machine, so this
        sample prints only whether it worked:
      </P>
      <Ex name="time/local-zone" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>It is found each time it is called, so a program sees a change the person makes while it runs.</li>
        <li>A name the zone database doesn&apos;t have is passed over, and so is a <C>TZ</C> written as a POSIX rule (<C>JST-9</C>). With none left, the zone is <C>UTC</C>, so <C>local_zone</C> never fails.</li>
        <li>Under <C>kavach test</C>, on a fake or frozen clock, the zone is <C>UTC</C>, or the one given to <C>time.freeze</C>, so a test gives the same answer on every machine.</li>
        <li>A <Link href="/docs/tools/the-kavach-command/record-and-replay/">replayed run</Link> reads the zone again, for <C>time.today()</C> too, so a replay on a machine in another zone can give another date.</li>
      </ul>
      <Table header={localSources().header} rows={localSources().rows} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/04-time.md" line={184} label="spec 14.4 · the machine's zone" />
        <SrcRef file="docs/decisions/0196-reading-the-machines-zone.md" label="decision 0196" />
        <SrcRef file="stdlib/time/time.kav" line={361} symbol="pub fn local_zone" />
        <SrcRef file={`${CONFORMANCE_14}/time-local-zone-is-a-known-zone.kav`} label="a known zone, tested" />
        <SrcRef file={`${CONFORMANCE_14}/time-local-zone-is-utc-on-a-test-clock.kav`} label="UTC in tests, tested" />
      </div>
      <H2>Where the zone rules come from</H2>
      <P>
        A named zone&apos;s rules come from the IANA time zone database, found once, when the program first needs a
        zone:
      </P>
      <Table header={zoneSources().header} rows={zoneSources().rows} />
      <P>
        When the system has a database, every zone comes from it, and a name it lacks is unknown. <C>UTC</C> and{" "}
        <C>Etc/UTC</C> need no database at all: they are offset zero everywhere, so they work on every machine:
      </P>
      <Ex name="time/zone-utc" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/decisions/0064-time-zones-through-jiff.md" label="decision 0064 · zones through jiff" />
        <SrcRef file="docs/decisions/0150-zone-data-built-in-on-linux.md" label="decision 0150 · built in on Linux" />
        <SrcRef file="runtime/core/src/zones.rs" line={25} symbol="fn offset_in" label="where zones are looked up" />
        <SrcRef file="runtime/core/Cargo.toml" label="the database per system" />
        <SrcRef file={`${CONFORMANCE_14}/zones-utc-needs-no-database.kav`} label="UTC, tested" />
      </div>
      <H2>A fixed offset</H2>
      <P>
        A <C>Zone</C> can also be a fixed offset from UTC, such as <C>+05:30</C>, which never changes.{" "}
        <C>z.iso(ms)</C> writes a moment as the clocks in the zone show it, with the offset:
      </P>
      <Ex name="time/zone-fixed" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>An offset of zero is written <C>Z</C>.</li>
        <li>An offset has seconds only when it needs them, as some zones&apos; oldest offsets do.</li>
        <li>An offset that can&apos;t be fails with <C>UnknownZone</C>, like an unknown name.</li>
        <li><C>z.at(ms)</C> and <C>z.iso(ms)</C> take a moment within ±<C>{zoneRange()}</C> ms of 1970, as their contract says.</li>
      </ul>
      <H2>Times as text</H2>
      <P>
        <C>time.parse_date</C> and three more read the formats <C>iso</C> writes. A <C>Time</C> and a{" "}
        <C>DateTime</C> have no zone, so their text can&apos;t have one. A moment needs a zone, so its text must:
      </P>
      <ModuleTable file="04-time.md" number="14.4" first="Function" heading="Times as text" />
      <Ex name="time/text" />
      <P>Each of them fails with <C>Invalid(text)</C> for anything else:</P>
      <Ex name="time/text-refused" />
      <Ex name="time/expanded-years" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Numbers have exactly the digits shown, so <C>9:05</C> and <C>2026-11-4</C> fail, and so does a sign where a digit should be.</li>
        <li>A year before 0 or after 9999 is written as <C>iso</C> writes it, with a sign or more digits, as ISO 8601&apos;s expanded years are: <C>-0005-01-01</C>, <C>12345-06-07</C> or <C>+12345-06-07</C>.</li>
        <li>A fraction of a second has 1 to 9 digits. Kavach keeps milliseconds, so digits past the third are dropped, not rounded: <C>.1239</C> is 123 ms.</li>
        <li>A leap second (<C>23:59:60</C>) fails: a <C>Time</C> has no such second.</li>
        <li>In JSON, a <C>Date</C>, <C>Time</C> and <C>DateTime</C> are this text too, with a <C>DateTime</C> in UTC: see <Link href="/docs/standard-library/json/decoding-into-a-type/#dates-and-times">Dates and times</Link>.</li>
        <li><C>parse_moment</C> reads back any moment <C>z.iso</C> wrote, seconds in the offset included.</li>
        <li>Other formats, such as <C>4 Nov 2026</C> or an HTTP date, take a pattern: see <Link href="/docs/standard-library/time/patterns/">Patterns</Link>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/04-time.md" label="spec 14.4 · times as text" />
        <SrcRef file={`${CONFORMANCE_14}/times-are-read-from-text.kav`} label="times from text, tested" />
        <SrcRef file={`${CONFORMANCE_14}/moments-are-read-only-with-an-offset.kav`} label="moments from text, tested" />
        <SrcRef file={`${CONFORMANCE_14}/zones-write-moments-with-their-offset.kav`} label="writing with an offset, tested" />
        <SrcRef file={`${CONFORMANCE_14}/zones-can-be-fixed-offsets.kav`} label="fixed offsets, tested" />
      </div>
      <H2>The time in a contract</H2>
      <P>Reading the clock needs no capability, but a contract may not do it: its answer would change from run to run.</P>
      <Ex name="time/clock-contract.fails" />
    </>
  ),
};
