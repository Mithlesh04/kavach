import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { OpTable } from "./operator-tables";
import { Ex, H2, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Time › Periods ----------
//
// Spec 14.4 *Periods*: time.Period, months, days and a Duration kept
// apart, as PostgreSQL's interval keeps them; adding one follows the
// calendar; ISO 8601 text and JSON. Every result is a checked sample's.

const TESTS = "tests/conformance/14-standard-library";

export const timePeriodsDoc: LessonDoc = {
  lead: "A Period is a length of calendar time: whole months, whole days and a Duration, kept apart. Adding one follows the calendar, so a month after January 31 is the end of February, and a day after noon is noon again, even when the clocks change.",
  simple: <>&quot;One month&quot; is not a fixed number of hours: February is shorter than March, and on the night the clocks change a day has 23 or 25 hours. A <C>Period</C> remembers &quot;1 month&quot; as a month, so adding it lands where a calendar says, as a subscription or a rent payment needs.</>,
  minutes: 6,
  before: ["standard-library/time"],
  body: (
    <>
      <P>
        <C>time.Period</C> and <C>time.parse_period</C> come from <C>use std.time</C>. They are written in Kavach, in{" "}
        <C>stdlib/time/period.kav</C>:
      </P>
      <Ex name="time/periods" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>P1Y2M3DT4H5.5S</C> is ISO 8601&apos;s way to write it: a year, 2 months, 3 days, then after <C>T</C> 4 hours and 5.5 seconds. A year is 12 months, so <C>months</C> is 14.</li>
        <li>January 31 and one month is February 29 in 2024, the month&apos;s last day; then a day more is March 1.</li>
        <li>The clocks in Berlin jump an hour forward on the night of 29 March 2026. One day after noon is noon again, 23 hours later, while 24 hours later is 13:00.</li>
      </ul>
      <H2>The fields</H2>
      <ModuleTable file="04-time.md" number="14.4" first="Field" heading="Periods" />
      <P>
        Each may be negative. Invariants keep <C>months</C> within ±12,000,000 (a million years), <C>days</C> within
        ±365,000,000, and the duration within ±10<sup>15</sup> ms.
      </P>
      <H2>Every function, method and operator</H2>
      <OpTable
        title="Making, reading and adding periods"
        sample="time/t-period"
        formHeader="Written"
        resultNote="due is 2024-01-31, start is 2026-01-31T22:00, and noon is noon on 28 March 2026 in Berlin. Each example is printed."
        rows={[
          ["time.Period(months:, days:, duration:)", "Make", "A period; any field may be left out, and is 0", "time.Period(months: 1, days: 2).iso()"],
          ["time.parse_period(text)", "Read", "The period ISO 8601 text writes; weeks are 7 days each", '(try time.parse_period("P2W1D")).days'],
          ["p.iso()", "Write", "Its ISO 8601 text", "time.Period(months: 14, days: 3, duration: 90.seconds).iso()"],
          ["p.months", "Months", "Whole months; a year is 12", "time.Period(months: 14).months"],
          ["p.days", "Days", "Whole days", "time.Period(days: 3).days"],
          ["p.duration", "Duration", "The rest, a Duration", "time.Period(duration: 3.hours).duration.ms"],
          ["d + p", "Add to a Date", "The months, then the days, as add_months and add_days move them", "(due + time.Period(months: 1, days: 1)).iso()"],
          ["dt + p", "Add to a DateTime", "The months, then the days, then the duration, on the wall clock", "(start + time.Period(months: 1, duration: 3.hours)).iso()"],
          ["z.add(ms, p)", "Add in a zone", "Months and days on the zone's calendar, the time of day kept; then the duration, as time that passes", "berlin.iso(berlin.add(noon, time.Period(days: 1)))"],
          ["a == b", "Equal", "When months, days and durations are: P1Y is P12M", 'time.Period(months: 12) == try time.parse_period("P1Y")'],
          ["a == b", "Not equal", "A day is not always 24 hours", "time.Period(days: 1) == time.Period(duration: 24.hours)"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong className="text-ink">Months first, then days, then the duration,</strong> as PostgreSQL and JavaScript&apos;s <C>Temporal</C> add them. A negative period goes back in the same order.</li>
        <li><C>z.add</C> resolves a skipped or repeated time of day as <Link href="/docs/standard-library/time/#time-zones">z.moment</Link> does. A period of only a duration is just <C>ms + p.duration.ms</C>.</li>
      </ul>
      <H2>A Date has no hours</H2>
      <P>
        A period with a duration other than 0 can&apos;t be added to a <C>Date</C>: there is no time of day to move.
        It breaks the <Link href="/docs/errors/contracts/require/">require</Link> of <C>+</C>, so add it to a{" "}
        <C>DateTime</C> instead:
      </P>
      <Ex name="time/period-date.panics" />
      <H2>As text</H2>
      <P>
        <C>p.iso()</C> writes a period as ISO 8601 writes a duration, and <C>time.parse_period</C> reads it back. It
        also reads weeks and a <C>-</C> before the <C>P</C>. Anything else fails with <C>Invalid(text)</C>:
      </P>
      <Ex name="time/period-text" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each part is written only when it is not 0, and a period of nothing is <C>PT0S</C>.</li>
        <li>Years are the whole twelves of the months; hours and minutes come from the duration. Days are never turned into weeks or months, nor hours into days.</li>
        <li>Seconds have their milliseconds as a fraction, without zeros at its end: <C>0.25S</C>.</li>
        <li>A negative part has its own sign, as PostgreSQL and Java write it: <C>P-1M-1D</C>.</li>
        <li>The units come in order, each at most once. Only seconds have a fraction, of 1 to 9 digits; digits past milliseconds are dropped.</li>
        <li>Refused: <C>P</C> or <C>PT</C> alone, units out of order, a fraction of days, hours or minutes, lower case, a comma before a fraction, spaces, and a period past the invariants&apos; limits.</li>
      </ul>
      <H2>In JSON</H2>
      <P>
        A <C>Period</C> is its ISO text in <Link href="/docs/standard-library/json/">JSON</Link> too. Decoding reads it
        as <C>parse_period</C> does, and other text is a problem that says what was expected:
      </P>
      <Ex name="time/period-json" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/04-time.md" line={288} symbol="## Periods" label="spec 14.4 · periods" />
        <SrcRef file="stdlib/time/period.kav" line={19} symbol="pub type Period" />
        <SrcRef file="stdlib/time/period.kav" line={50} symbol="pub fn parse_period" />
        <SrcRef file="stdlib/time/time.kav" line={121} symbol="pub fn add(self, other: Period) -> Date" label="d + p" />
        <SrcRef file="stdlib/time/time.kav" line={291} symbol="pub fn add(self, ms: Int, p: Period)" label="z.add" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/periods-read-and-write-iso-text.kav`} label="text, tested" />
        <SrcRef file={`${TESTS}/periods-refuse-anything-else.kav`} label="refused text, tested" />
        <SrcRef file={`${TESTS}/periods-equal-by-their-parts.kav`} label="equality, tested" />
        <SrcRef file={`${TESTS}/periods-in-a-zone-follow-its-calendar.kav`} label="in a zone, tested" />
        <SrcRef file={`${TESTS}/periods-with-a-duration-do-not-add-to-dates.kav`} label="dates, tested" />
        <SrcRef file={`${TESTS}/periods-are-iso-text-in-json.kav`} label="JSON, tested" />
      </div>
    </>
  ),
};
