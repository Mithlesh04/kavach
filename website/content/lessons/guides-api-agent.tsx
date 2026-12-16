import Link from "next/link";
import { CodeBlock } from "@/components/code-block";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import { Terminal } from "@/components/terminal";
import type { LessonDoc } from "@/lib/chapter";
import { guideProject } from "./guide-parts";
import { H2, Note, P } from "./parts";

// ---------- Guides › An Agent That Calls an HTTP API ----------
//
// guides/parcel-api.project: a capability that calls a carrier's HTTP API
// with a key from the environment, run against a fake carrier in the same
// project, which answers well, busy, broken, oddly and too late.

const main = "src/main.kav", carrier = "src/carrier.kav", fake = "src/fake_carrier.kav";
const ship = guideProject("parcel-api", [main, carrier, fake, "src/main.test.kav", "kavach.toml"]);
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const guideApiAgentDoc: LessonDoc = {
  lead: "One task from start to finish: an agent that books parcels through a carrier's HTTP API, with a key from the environment, retries, a time limit, rules on every call, and a test against a fake carrier.",
  simple: <>The agent is the person at the desk who decides to send a parcel. Behind them, a clerk knows how to phone the carrier: the number, the password, what to do when the line is busy. The desk never sees the password.</>,
  minutes: 12,
  before: ["agents/your-own-capabilities/implementing-one", "networks/http/calling-an-api"],
  body: (
    <>
      <H2>1. What the agent may do</H2>
      <P>The capability names the action, and the ways it can go wrong. It says nothing about HTTP:</P>
      <CodeBlock code={ship.piece(carrier, "pub capability Carrier")} file={carrier} />
      <CodeBlock code={ship.piece(main, "agent Shipper")} file={main} />
      <P>
        The agent may book parcels up to 30 kilos, 200 an hour, and the warehouse decides about the heavy ones. It can&apos;t
        open any other address: <C>Net</C> isn&apos;t in its <C>can</C>.
      </P>
      <H2>2. The code that calls the API</H2>
      <CodeBlock code={ship.piece(carrier, "pub type HttpCarrier")} file={carrier} />
      <ul className={list}>
        <li><strong className="text-ink">The key is a <C>secret</C> field.</strong> It can&apos;t be printed or logged by mistake, and the agent never sees it.</li>
        <li><strong className="text-ink">A time limit.</strong> <C>.timeout(3.seconds)</C> gives up on an answer that is too slow.</li>
        <li><strong className="text-ink">Retries, only where they help.</strong> A busy or broken carrier is asked up to 3 times, with a longer pause each time. An answer that makes no sense isn&apos;t asked again.</li>
        <li><strong className="text-ink">Nothing is booked twice.</strong> <C>agents.call_key()</C> is the same when a call runs again after a crash, so a carrier that knows the <C>idempotency-key</C> header drops the repeat. Book one parcel after another: <Link href="/docs/agents/durable-agents/#calls-made-at-the-same-time">calls made at the same time</Link> can share a key.</li>
        <li><strong className="text-ink">The answer is checked.</strong> <C>{"json.decode<Label>"}</C> fails when the carrier sends something else.</li>
      </ul>
      <H2>3. The key comes from outside</H2>
      <CodeBlock code={ship.piece(main, "fn start")} file={main} />
      <P>
        The key isn&apos;t in the code: <Link href="/docs/tools/environment-variables/">env</Link> reads it when the program
        starts. A key written in the program gets{" "}
        <Link href="/docs/agents/secrets/keys-in-the-program/">a warning</Link>.
      </P>
      <H2>4. A fake carrier to try it on</H2>
      <P>
        No real service is called on this page. A small server in the same project plays the carrier, and the item decides
        how it behaves:
      </P>
      <CodeBlock code={ship.piece(fake, "pub fn answer")} file={fake} />
      <H2>5. Run it</H2>
      <CodeBlock code={ship.piece(main, "fn demo")} file={main} />
      <Terminal session={ship.said("run src/main.kav demo")} />
      <ul className={list}>
        <li><C>book</C> is booked at once, and <C>busy</C> at the third try.</li>
        <li><C>broken</C> answers 500 each time, <C>odd</C> sends JSON without a tracking number, and <C>slow</C> runs out of time. Each ends in its own error.</li>
        <li>The <C>anvil</C> of 31 kilos breaks the agent&apos;s limit, so the carrier is never called.</li>
      </ul>
      <P>
        For the real service, give the agent its address and key: <C>CARRIER_URL</C> and <C>CARRIER_KEY</C>. Try{" "}
        <C>kavach run --dry-run</C> first: it calls nothing.
      </P>
      <H2>6. Test it</H2>
      <P>
        Two tests give the agent a paper carrier, to check its rules. The third runs the HTTP code itself against the fake
        server, with a made-up key in the test&apos;s own environment:
      </P>
      <CodeBlock code={ship.file("src/main.test.kav")} file="src/main.test.kav" />
      <Terminal session={ship.said("test --seed 7")} />
      <Note>
        Agents are <Link href="/docs/tools/stable-and-experimental/">experimental</Link> in 1.0: a later version may
        change how they are written.
      </Note>
      <H2>The whole program</H2>
      <CodeBlock code={ship.file(main)} file={main} />
      <CodeBlock code={ship.file(carrier)} file={carrier} />
      <CodeBlock code={ship.file(fake)} file={fake} />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/02-declaring-capabilities.md" label="spec 8.2 · capabilities" />
        <SrcRef file="docs/spec/14-standard-library/11-http/01-client.md" label="spec 14.11 · the HTTP client" />
        <SrcRef file="website/content/samples/guides/parcel-api.project/runs" label="the commands this page runs" />
      </div>
    </>
  ),
};
