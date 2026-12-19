import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, P } from "./parts";
import { Table } from "./spec-table";

const TESTS = "tests/conformance/08-capabilities";

export const secretTasksDoc: LessonDoc = {
  lead: "A secret stays a secret when it goes to another task, thread, core or process, and when it comes back.",
  simple: <>When you hand the sealed envelope to a helper in another room, it stays sealed on the way there and on the way back.</>,
  minutes: 4,
  before: ["agents/secrets/secret-results", "concurrency/how-tasks-run"],
  body: (
    <>
      <P>
        Here a token goes to a <Link href="/docs/concurrency/how-tasks-run/">task of each kind</Link>, and a new
        token comes back. The function says both in its first line: the parameter is <C>secret</C>, and so is the
        result.
      </P>
      <Ex name="agents/secret-tasks" />
      <P>Secrets and tasks, at a glance:</P>
      <Table
        wrapFirst
        header={["Way to another task", "How a secret goes in", "What comes out"]}
        rows={[
          ["`spawn`, a task on this core", "through a `secret` parameter", "a secret, from a function with `-> secret T`"],
          ["`spawn thread`, a thread of its own", "the same", "the same"],
          ["`spawn cores`, another core", "the same", "the same"],
          ["`spawn process`, another process", "the same: it is sent through a pipe, never in the command line or the environment variables, where other programs can read it", "the same"],
          ["A channel", "in a record's `secret` field, not by itself", "the record, with the field still secret"],
          ["`Shared(key)`", "when it is made: the whole `Shared` is a secret then", "`get()` gives a secret"],
          ["A loop `on cores`, or `parallel_map`", "as the list it works on", "what it makes from secrets is a secret"],
        ]}
      />
      <H2>What wait gives stays secret</H2>
      <P>The task itself is a secret too, so neither can be printed:</P>
      <Ex name="agents/secret-task-wait.fails" />
      <H2>Through a channel</H2>
      <P>
        The task at the other end of a <Link href="/docs/concurrency/channels/">channel</Link> can&apos;t know that
        a plain value is a secret. So a secret can&apos;t be sent by itself:
      </P>
      <Ex name="agents/secret-channel-bare.fails" />
      <P>Send it in a record whose field is <C>secret</C>. The mark goes along with it:</P>
      <Ex name="agents/secret-channel" />
      <H2>In a shared value</H2>
      <P>
        A <Link href="/docs/memory/shared-state/"><C>Shared</C></Link> made from a secret is a secret. One that was
        made from ordinary data takes no secret later, as another task could read it without knowing:
      </P>
      <Ex name="agents/secret-shared.fails" />
      <H2>Work on several cores</H2>
      <P>
        What <C>parallel_map</C> or a loop <C>on cores</C> makes from secrets is a secret:
      </P>
      <Ex name="agents/secret-cores.fails" />
      <H2>When a task panics</H2>
      <P>
        The message hides the values made from a secret in a task of every kind. Here it comes back from another
        process:
      </P>
      <Ex name="agents/secret-task-panic" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/07-secrets.md" label="spec 8.7 · tasks, and between tasks" />
        <SrcRef file={`${TESTS}/every-kind-of-task-takes-and-gives-a-secret.kav`} label="every kind of task, tested" />
        <SrcRef file={`${TESTS}/a-task-takes-a-secret-only-when-secret.kav`} label="the parameter, tested" />
        <SrcRef file={`${TESTS}/a-secret-field-goes-through-a-channel.kav`} label="channels, tested" />
        <SrcRef file={`${TESTS}/a-shared-value-lets-no-secret-out.kav`} label="Shared, tested" />
        <SrcRef file={`${TESTS}/parallel-work-on-secrets-gives-secrets.kav`} label="cores, tested" />
        <SrcRef file={`${TESTS}/a-panic-in-any-task-hides-its-secrets.kav`} label="panics, tested" />
      </div>
    </>
  ),
};
