import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Testing › Agents in tests ----------
//
// Spec 11.6: after the generated tests, `kavach test` explores each agent
// with scenarios of generated events, moving the clock across limit
// windows and answering approvals; it checks contracts, panics, secrets and
// the audit log, and shows findings that don't fail the run.

const SPEC = "docs/spec/11-testing/06-agents-are-explored.md";
const TESTS = "tests/conformance/11-testing";

/** What each scenario varies (spec 11.6). */
const VARIED: string[][] = [
  ["The agent", "A fresh one each time: no state file, no journal, its audit log kept in memory"],
  ["Capability calls", "Each call of the program's own capabilities gives a generated value or one of its declared errors"],
  ["AI answers", "`ask<T>` gives a generated `T`, so every answer the model could give is covered"],
  ["Events", "1 to 8 events, each to one of the agent's handlers, with generated arguments. The numbers in its `limit` and `approve` conditions are tried too, so `amount > 5_000` is reached with 5,001"],
  ["Time", "Before each event after the first, the clock moves on: not at all, 1 second, or just under or over a limit's window"],
  ["Approvals", "Each request is approved, rejected or timed out; a timed-out call is refused with `Denied`"],
];

/** The marks in the report, read from the samples on this page. */
const MARKS: string[][] = [
  ["`✓`", "A rule held in every scenario", "`✓ every capability call is in the audit log`"],
  ["`✗`", "A rule broke: the run fails, and the scenario's events are shown", "`✗ scenario 1: panicked (index 0 is out of range: the list has 0 items)`"],
  ["`!`", "A finding: every rule held, but a reviewer should look", "`! Email.send fails after Payments.refund succeeded in 91 scenarios`"],
];

export const agentsInTestsDoc: LessonDoc = {
  lead: "kavach test explores each agent: it sends it many made-up runs of events, moves the clock across its limit windows and answers its approvals every way, then checks what the agent declared.",
  simple: (
    <>
      Before a new bank clerk works alone, a trainer plays many made-up customers at them: small refunds, huge ones,
      a manager who says no, a manager who never answers. The trainer then checks that the clerk kept every rule.{" "}
      <C>kavach test</C> is that trainer for your agents.
    </>
  ),
  minutes: 6,
  before: ["errors/testing", "agents/agents"],
  body: (
    <>
      <P>
        After the generated tests, <C>kavach test</C> explores each{" "}
        <Link href="/docs/agents/agents/">agent</Link> of the program&apos;s own code. It sends the agent many
        made-up runs of events, called <strong>scenarios</strong>, while it varies everything outside the
        agent&apos;s control. You write no test for it:
      </P>
      <Ex name="testing/explore.test" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each <C>limit</C> rule gets a line with how many calls it allowed and refused.</li>
        <li>The <C>approve</C> rule gets a line with how many requests were approved, rejected and timed out.</li>
        <li>The last line is a finding: the refund went through, then the email failed, and the event ended there.</li>
      </ul>
      <H2>What a scenario varies</H2>
      <Table header={["What", "How"]} rows={VARIED} />
      <P>
        Each agent gets as many scenarios as a function gets generated cases: 200 by default, more with{" "}
        <C>--deep</C>. Every choice comes from the run&apos;s seed, so <C>--seed</C> repeats the run exactly. A run
        that names one function or block (<C>--fn</C>, <C>--test</C>) explores nothing.
      </P>
      <H2>What fails the run</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>A handler panics, or breaks a contract. A panic at the handler&apos;s own <C>require</C> means the event wasn&apos;t valid, and the scenario is skipped.</li>
        <li>A <Link href="/docs/agents/secrets/">secret</Link> of the event&apos;s arguments reaches the audit log, a prompt or the output.</li>
        <li>A capability call has no entry in the audit log.</li>
      </ul>
      <P>A failure shows the scenario as it ran, with each event it sent and the time between them:</P>
      <Ex name="testing/explore-panic.test" />
      <H2>Findings</H2>
      <P>Some behaviour keeps every rule but may still be a mistake. Kavach shows it as a finding, which doesn&apos;t fail the run:</P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><strong>A failure after a success.</strong> In one event, one capability call succeeded, a later call of another failed, and nothing else was done about it.</li>
        <li><strong>A rule never reached.</strong> A <C>limit</C> rule or an <C>approve</C> that no scenario&apos;s call came to: it went untested.</li>
        <li><strong>A limit broken in <C>observe</C> mode,</strong> where the guard only reports it.</li>
      </ul>
      <Table header={["Mark", "Means", "Example"]} rows={MARKS} />
      <Note>
        An agent whose handlers take a value that can&apos;t be generated is listed as not explored, with why. So is
        one that reaches C or raw memory: exploring runs in the interpreter, so such handlers are tested by examples
        and <C>test</C> blocks only.
      </Note>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 11.6 · agents are explored" />
        <SrcRef file="compiler/interp/src/testing/explore.rs" label="the explorer" />
        <SrcRef file="compiler/interp/src/testing/explore_report.rs" label="the report" />
        <SrcRef file={`${TESTS}/agents-are-explored.kav`} label="explored, tested" />
        <SrcRef file={`${TESTS}/explored-approvals-time-out.kav`} label="approvals, tested" />
        <SrcRef file={`${TESTS}/explored-secrets-stay-hidden.kav`} label="secrets, tested" />
        <SrcRef file={`${TESTS}/a-finding-does-not-fail-the-run.kav`} label="findings, tested" />
      </div>
    </>
  ),
};
