import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, Files, H2, Note, P, Syntax } from "./parts";

// ---------- Your Own Capabilities ----------
//
// Spec 8.2: declaring one, the refusal Kavach adds to its error (decision
// 0310), implementing it, and methods with code of their own (0311).

const TESTS = "tests/conformance/08-capabilities";

export const ownCapsDoc: LessonDoc = {
  lead: "Declare a capability for an outside system your code depends on, such as payments or email. Code calls it by name; who answers is decided elsewhere.",
  simple: <>Like a wall socket: your code plugs into &quot;payments&quot; without caring what is behind the wall. Tests plug in a fake and production plugs in the real one, and the code that calls it doesn&apos;t change.</>,
  minutes: 5,
  before: ["agents/capabilities", "types/interfaces"],
  body: (
    <>
      <Syntax code={"capability Name {\n    fn method(param: Type) -> Result ! Error\n}"} />
      <Ex name="agents/own-implement" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>capability Payments</C> lists what the outside system can do, like an interface.</li>
        <li><C>TestBank</C> implements it. A real one would talk to the bank over the network.</li>
        <li>The agent <C>Shop</C> calls <C>Payments.charge</C> without knowing which implementation answers.</li>
      </ul>
      <Note>
        Tests hand in a fake implementation and production a real one, without changing the code that calls it.
        See <Link href="/docs/errors/testing/fakes/">Fakes</Link> for how a test hands one in.
      </Note>
    </>
  ),
};

export const declareCapDoc: LessonDoc = {
  lead: "A capability names methods. Every call can be refused, so Kavach adds the error Denied(reason: String) to each method by itself.",
  simple: <>Declaring a capability is like writing the menu of what an outside service can do. Every item must allow for the answer &quot;no&quot;, because a limit, a person or a missing service can always refuse.</>,
  minutes: 3,
  body: (
    <>
      <P>
        A limit, a person who says no, or a missing implementation can refuse any call. So the error of every method has
        one more case, <C>Denied(reason: String)</C>. You don&apos;t write it: Kavach adds it to <C>PayError</C> here.
        Nothing implements <C>Payments</C> in this program, so the call is refused:
      </P>
      <Ex name="agents/own-declare" />
      <P>A <C>match</C> that forgets the refusal is a compile error, so it can&apos;t be missed:</P>
      <Ex name="agents/own-denied-missed.fails" />
      <H2>A method with no error</H2>
      <P>
        A method that never fails by itself can still be refused. Its call then fails with{" "}
        <C>CapabilityError.Denied(reason)</C>, a type every program has, with no <C>use</C>:
      </P>
      <Ex name="agents/own-no-error" />
      <P>So the call needs <C>try</C>, <C>catch</C> or <C>match</C>, as any call that can fail:</P>
      <Ex name="agents/own-no-error.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Writing <C>Denied(reason: String)</C> in the union yourself means the same, and older code that does keeps working.</li>
        <li>The error is a union of your own package. <C>String</C>, <C>Error</C> or another package&apos;s union is a compile error there.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/02-declaring-capabilities.md" label="spec 8.2 · every call can be refused" />
        <SrcRef file="docs/decisions/0310-denied-without-writing-it.md" label="decision 0310 · why" />
        <SrcRef file={`${TESTS}/a-capability-method-may-declare-no-error.kav`} label="no error, tested" />
        <SrcRef file={`${TESTS}/a-refusal-nobody-wrote-must-be-matched.kav`} label="the missed refusal, tested" />
      </div>
    </>
  ),
};

export const implementCapDoc: LessonDoc = {
  lead: "An implementation is an ordinary type with type Name: Capability, giving a body to each method.",
  simple: <>If the capability is the menu, the implementation is the kitchen that actually cooks each dish. It is an ordinary type, and it may need permissions of its own, such as reading files.</>,
  minutes: 3,
  body: (
    <>
      <P>
        An implementation may need capabilities of its own. This one reads files, and only inside{" "}
        <C>./inbox</C>, so the agent using it can&apos;t read anything else, whatever name it is given:
      </P>
      <Ex name="agents/uc-files" />
      <P>
        A real payments implementation would need <C>Net</C> to reach the bank. An agent is granted a capability
        whole (<C>can Payments</C>) or one method at a time (<C>can Inbox.read</C>).
      </P>
      <H2>It keeps the whole promise</H2>
      <P>
        An implementation has each of the capability&apos;s methods, with the same parameters, value and error. One left
        out, or one that differs, is a compile error:
      </P>
      <Ex name="agents/own-missing-method.fails" />
      <P>
        Two things are its own. Its <C>uses</C> may differ, as with <C>./inbox</C> above. And a method that never fails
        may leave out its error. The call can still be refused by a limit:
      </P>
      <Ex name="agents/own-never-fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/02-declaring-capabilities.md" line={29} symbol="An implementation keeps the promise" label="spec 8.2 · implementations" />
        <SrcRef file="tests/conformance/08-capabilities/implementations-have-every-method.kav" label="every method, tested" />
        <SrcRef file="tests/conformance/08-capabilities/implementations-match-the-capabilitys-methods.kav" label="same methods, tested" />
      </div>
    </>
  ),
};

export const bodyCapDoc: LessonDoc = {
  lead: "A capability's methods can hold their own code. Then an agent starts with nothing to hand over: Helper.start().",
  simple: <>Usually the menu and the kitchen are apart. When there is only one kitchen, you can write the recipe on the menu itself. A test still brings its own pretend kitchen.</>,
  minutes: 4,
  before: ["agents/your-own-capabilities/implementing-one"],
  body: (
    <>
      <P>
        When a capability has one implementation, write its code in the methods themselves. There is no type to declare,
        and <C>start</C> needs no argument:
      </P>
      <Ex name="agents/own-body" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The code says what it uses itself, here <C>uses Console</C>. The agent&apos;s <C>can</C> lists only <C>Email.send</C>.</li>
        <li>Limits, approvals, dry runs and the audit log work as for any implementation.</li>
        <li>It takes no <C>self</C> and keeps no values. When it needs a key or an address given from outside, write <Link href="/docs/agents/your-own-capabilities/implementing-one/">a type that implements the capability</Link>.</li>
        <li>An implementation given to <C>start</C> runs instead of it.</li>
      </ul>
      <H2>It can call your own functions</H2>
      <P>
        The code is a function like any other, so it can call the functions you already have. Keep the long work there,
        and let the method say what the agent may do:
      </P>
      <Ex name="agents/own-body-calls" />
      <P>Every method has code, or none has:</P>
      <Ex name="agents/own-body-mixed.fails" />
      <H2>A test never runs it</H2>
      <P>
        A test must not send a real email by surprise, so <C>kavach test</C> never runs this code. An agent started
        without an implementation has its call refused there. Give the agent a fake:
      </P>
      <Ex name="testing/own-body.test" />
      <P>
        So a function that calls <C>Helper.start()</C> itself can&apos;t be tested this way: its agent has no fake. Let the
        function take the agent as a parameter instead.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/02-declaring-capabilities.md" label="spec 8.2 · methods with a body" />
        <SrcRef file={`${TESTS}/a-capability-with-bodies-implements-itself.kav`} label="its own implementation, tested" />
        <SrcRef file={`${TESTS}/an-implementation-given-replaces-the-bodies.kav`} label="a given one wins, tested" />
        <SrcRef file={`${TESTS}/capability-methods-all-have-bodies-or-none.kav`} label="all or none, tested" />
      </div>
    </>
  ),
};

export const refusedCapDoc: LessonDoc = {
  lead: "A refused call fails with Denied(reason), an ordinary error: match on it like any other.",
  simple: <>A refused call is like a letter sent back with the reason stamped on it. You get an ordinary error that says why, and you handle it the same way as any other error.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="agents/own-refused" />
      <P>
        The reason says what refused it: a broken limit, a person who said no, or no implementation. Handle{" "}
        <C>Denied</C> apart from the system&apos;s own errors, such as a declined card or a bank that is down.
      </P>
      <P>
        The <C>_</C> arm is needed: <Link href="/docs/agents/running-an-agent/">a send can always fail</Link> with
        something else too, such as a panic in the handler.
      </P>
    </>
  ),
};

export const twoNamesDoc: LessonDoc = {
  lead: "Two modules may each declare a capability of one name. They are two capabilities: name each through its module, in uses, can, limit, approve and a test's with.",
  simple: <>Two shops in one street can both have a till. Paying at one isn&apos;t paying at the other, so you say which shop you mean.</>,
  minutes: 3,
  before: ["agents/your-own-capabilities/declaring-a-capability"],
  body: (
    <>
      <P>
        A capability is known by its declaration, not by its name alone. Here <C>pay</C> and <C>shop</C> each declare
        a <C>Payments</C>, and the agent uses both:
      </P>
      <Files name="agents/two-payments" first={["src/main.kav", "src/pay.kav", "src/shop.kav"]} />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>can pay.Payments, shop.Payments</C> names each through its module, as a type is named. Granting one never grants the other.</li>
        <li><C>start</C> gives both under the name they share, <C>Payments:</C>. The value&apos;s type says which one it is for: <C>Refunder</C> implements <C>pay.Payments</C>. A type that implements both is a compile error.</li>
        <li>The handler&apos;s calls reach each one&apos;s own implementation, and the limit holds for <C>pay.Payments.refund</C> only.</li>
      </ul>
      <P>A <C>limit</C> or <C>approve</C> that names the shared name alone could mean either, so it is an error:</P>
      <Files name="agents/two-payments-rule.fails" first={["src/main.kav", "src/pay.kav", "src/shop.kav"]} outcome="refused" />
      <P>
        A message names a capability through its module only when another module declares one of that name too. A
        test fakes one the same way: <C>with pay.Payments.refund = …</C>, as on{" "}
        <Link href="/docs/errors/testing/test-blocks/#faking-one-method">test blocks</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/08-capabilities-and-agents/02-declaring-capabilities.md" line={41} label="spec 8.2 · known by its declaration" />
        <SrcRef file="docs/spec/08-capabilities-and-agents/03-agents.md" line={77} label="spec 8.3 · two of one name" />
      </div>
    </>
  ),
};
