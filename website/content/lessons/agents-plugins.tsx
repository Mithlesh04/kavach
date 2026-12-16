import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Files, H2, Note, P } from "./parts";
import { ModuleTable, Table } from "./spec-table";

// ---------- Plugins ----------
//
// Spec 8.10: std.plugin's plugin.load<T> loads Kavach source while the
// program runs (a game's mods), checks it against the interface T and the
// capabilities the program grants, and runs it in a sandboxed process of
// its own. The sample runs: kavach-plugin-host sits beside kavach, and
// each plugin runs in its own sandboxed process.

const SPEC = "docs/spec/08-capabilities-and-agents/10-plugins.md";

/** What a plugin may `use`, and what it may not (spec 8.10, rule 5). */
const MAY_USE: string[][] = [
  ["`std.math`, `std.text`, `std.collections`, `std.vec`", "Yes", "Pure: the same answer on every machine"],
  ["`std.json`, `std.regex`, `std.base64`", "Yes", "Pure"],
  ["`std.random`", "Yes", "Its keys need no capability"],
  ["The prelude", "Yes", "Lists, text, numbers and the rest"],
  ["`host`", "Yes", "The program's own types and capabilities"],
  ["Any other `std` module (`std.fs`, `std.time`, `std.net`, …)", "No", "It would read the clock, the disk or the machine"],
  ["`unsafe`, `extern`, `agent`, `spawn`, `parallel_map`, `gpu`, embedded files", "No", "Each is an error when the plugin is loaded"],
];

/** What can go wrong, and what the program gets (spec 8.10, rules 6 and 8). */
const OUTCOMES: string[][] = [
  ["The plugin doesn't check, misses a method of `T`, or uses what it may not", "`plugin.load` fails with `PluginError.Rejected(errors)`", "None of it has run"],
  ["A call runs past its `steps` or `memory`", "That call fails with `Denied(reason)`", "`forever.kav: it ran out of steps: 200000`"],
  ["A call panics, nests too deep, or takes longer than 10 seconds", "That call fails with `Denied(reason)`", "The reason starts with the plugin's name"],
  ["The plugin's process crashes or breaks a rule of its sandbox", "That call fails with `Denied(reason)`", "The next call starts a new process"],
];

export const pluginsDoc: LessonDoc = {
  lead: "plugin.load<T> loads Kavach source while the program runs, such as a game's mods. The program decides what a plugin may touch, and each plugin runs in a sandboxed process of its own.",
  simple: (
    <>
      A theatre lets a visiting group put on a show. The group gets the stage, the lights and a set time, and
      nothing else: no keys to the office, no money from the till. A plugin is that visiting group. The program
      hands it only the things it may use, and a guard ends the show when time runs out.
    </>
  ),
  minutes: 8,
  before: ["agents/your-own-capabilities", "types/interfaces"],
  body: (
    <>
      <P>
        A <strong>plugin</strong> is Kavach source that a program loads while it runs: a game&apos;s mods, a
        creator&apos;s job script, a service&apos;s extension. <C>std.plugin</C> has one function,{" "}
        <C>plugin.load&lt;T&gt;</C>. Its arguments are:
      </P>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>T</C>, an <Link href="/docs/types/interfaces/">interface</Link> the program declares: the functions it will call.</li>
        <li>The plugin&apos;s name, for messages, and its source text.</li>
        <li>An implementation for each capability the program grants, named by its capability: <C>Jobs: GameJobs(…)</C>.</li>
        <li><C>steps:</C> and <C>memory:</C>, its budgets (1,000,000 steps and 64 MB by default).</li>
      </ul>
      <P>
        Here a heist game lets players write job scripts. The game&apos;s code is in <C>src/main.kav</C>; the scripts
        are in <C>mods/</C>:
      </P>
      <Files name="agents/plugin-game" first={["src/main.kav", "mods/vault-run.kav", "mods/forever.kav", "mods/greedy.kav"]} />
      <Note>
        A plugin runs in <C>kavach-plugin-host</C>, a small program that <C>kavach build</C> puts beside the
        program, in a sandboxed process of its own.
      </Note>
      <H2>The plugin file</H2>
      <P>
        A plugin is a plain <C>.kav</C> file. It has a <C>pub fn</C> for each method of <C>T</C>: the same name, the
        same parameters without <C>self</C>, the same result and error. It sees the program&apos;s types and
        capabilities through the module <C>host</C>. <C>script.on_start(42)</C> in the game runs the plugin&apos;s{" "}
        <C>on_start</C>.
      </P>
      <H2>Rules for the program</H2>
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>
          <strong>Every method of <C>T</C> can be refused.</strong> Its error is a union with the variant{" "}
          <C>Denied(reason: String)</C>, as a capability method&apos;s is. <C>T</C> has no <C>inout</C> parameters and
          isn&apos;t generic.
        </li>
        <li>
          <strong>Only plain data crosses.</strong> Arguments and results are copied between the program and the
          plugin as <Link href="/docs/standard-library/json/">JSON</Link>: numbers, <C>Bool</C>, <C>String</C>,{" "}
          <C>Bytes</C>, lists, dicts, sets, optionals, tuples, and records and unions made of these. A float&apos;s{" "}
          <C>NaN</C> and infinities arrive as <C>none</C>.
        </li>
        <li>
          <strong>Only the program&apos;s own capabilities can be granted</strong>, those declared with{" "}
          <C>capability</C>. Granting <C>Fs</C> or <C>Net</C> is a compile error. So everything a plugin does to the
          outside world goes through code the program wrote, such as <C>GameJobs</C>.
        </li>
        <li><C>plugin.load</C> uses what it grants: <C>load_job</C> writes <C>uses Jobs</C>.</li>
        <li><C>plugin.load&lt;T&gt;</C> is written on one line. The arguments after it may go on lines of their own.</li>
      </ul>
      <H2>What a plugin may use</H2>
      <P>
        A plugin has no default capabilities: its functions use only what <C>plugin.load</C> grants, written in their{" "}
        <C>uses</C>. Of the standard library it gets only the pure parts. So a call&apos;s result depends only on its
        arguments and on what the program&apos;s capabilities answer, and it is the same on every machine.
      </P>
      <Table header={["In a plugin", "Allowed", "Why"]} rows={MAY_USE} />
      <P>
        A plugin keeps no state between calls and reads nothing from disk. What it needs is passed in through its
        calls and given back as their results, as <C>on_alarm</C>&apos;s <C>guards</C> is.
      </P>
      <H2>When a plugin oversteps</H2>
      <P>
        The plugin is checked when it is loaded, as <C>kavach check</C> checks a file. Each call has a budget of{" "}
        <C>steps</C>: each function call and each turn of a loop is one, counted the same way on every machine. A call
        that can&apos;t finish fails, and the program goes on:
      </P>
      <Table header={["What happens", "What the program gets", "Then"]} rows={OUTCOMES} />
      <P>
        For <C>greedy.kav</C> above, <C>Rejected</C> lists one line per error: <C>std.fs</C> can&apos;t be used by a
        plugin, <C>fs.read_text</C> needs <C>Fs</C>, which it isn&apos;t given, and <C>on_alarm</C> is missing. The
        program&apos;s own capabilities can refuse too: <C>GameJobs.place_target</C> fails with <C>NoRoom</C>, and
        the plugin handles it or passes it on.
      </P>
      <H2>The sandbox</H2>
      <P>
        Each <C>plugin.load</C> starts one process for that plugin, <C>kavach-plugin-host</C>, which has the
        interpreter in it. It locks itself in before it reads the source, so the source is checked and run inside
        the sandbox. It can&apos;t open a file, a network connection or another program:
      </P>
      <ModuleTable file="08-capabilities-and-agents/10-plugins.md" number="8.10" first="System" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Calls cross by the host&apos;s standard input and output, one line of JSON each way. A capability call comes back to the program, which runs its implementation while the call waits.</li>
        <li>Steps are counted in the host. The system limits its memory (the <C>memory</C> budget, and 512 MB for the interpreter), and the program ends a call that takes longer than 10 seconds.</li>
        <li>A call costs a round trip on a pipe, tens of microseconds. Give capabilities that take lists where a plugin would call them many times.</li>
        <li>Where the host can&apos;t be sandboxed (macOS for now, the browser playground), or isn&apos;t beside the program, <C>plugin.load</C> fails with <C>Rejected</C> and says why.</li>
      </ul>
      <H2>Loading again</H2>
      <P>
        A plugin keeps no state, so loading its new source and using the new value loses nothing. To pick up new
        versions while it runs, a program watches its plugins&apos; folder with{" "}
        <Link href="/docs/standard-library/files/watching-for-changes/"><C>fs.watch</C></Link> and loads the changed
        file again. Programs that run a simulation together (lockstep, replays) load the same source with the same
        budgets.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 8.10 · plugins" />
        <SrcRef file="docs/decisions/0219-safe-mod-scripts.md" label="decision 0219" />
        <SrcRef file="stdlib/plugin/plugin.kav" label="std.plugin" />
        <SrcRef file="compiler/driver/src/plugins/child.rs" line={100} label="what a plugin may not use" />
        <SrcRef file="runtime/process/src/plugins.rs" line={83} label="the plugin's process" />
        <SrcRef file="tools/cli/tests/plugins.rs" line={251} symbol="a_mod_that_reaches_further_is_refused_when_loaded" label="refused, tested" />
        <SrcRef file="tools/cli/tests/plugins.rs" line={277} symbol="a_mod_that_runs_too_long_or_too_big_fails_that_call" label="out of steps, tested" />
        <SrcRef file="tools/cli/tests/plugins.rs" line={306} symbol="the_host_can_reach_no_file_network_or_program" label="sandbox, tested" />
      </div>
    </>
  ),
};
