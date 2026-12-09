import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { OpTable } from "./operator-tables";
import { Ex, H2, P } from "./parts";
import { ModuleTable } from "./spec-table";

// ---------- Memos ----------
//
// Spec 14.37: std.memo, written in Kavach (stdlib/memo/memo.kav,
// decision 0197): a function's last result, given again while it is
// called with the same props. The samples count how often the function
// runs, through a Shared counter.

const SPEC = "docs/spec/14-standard-library/37-memo.md";
const TESTS = "tests/conformance/14-standard-library";
const list = "m-0 flex list-disc flex-col gap-1.5 pl-5";

export const memoDoc: LessonDoc = {
  lead: "std.memo keeps a function's last result, and gives it again while the function is called with the same props. A UI framework uses it to skip drawing a part of the screen whose props didn't change. It is written in Kavach.",
  simple: <>A teacher marks a test and writes the mark on it. If you hand in the very same test again, she reads the mark she wrote instead of marking it again. Hand in a changed test, and she marks it anew.</>,
  minutes: 4,
  before: ["memory/shared-state", "functions/lambdas"],
  body: (
    <>
      <P>
        <C>memo.new(f)</C> makes a <C>Memo</C> of the function <C>f</C>. Each <C>m.call(props)</C> runs <C>f</C> only
        when <C>props</C> differ from the last call&apos;s; otherwise it gives the kept result. This sample counts how
        often the function runs:
      </P>
      <Ex name="memo/basics" />
      <ul className={list}>
        <li>The second call&apos;s <C>Row</C> is built anew, but it is equal to the first, so the kept result comes back.</li>
        <li>The third call changes <C>count</C>, so the function runs again, and its new result is kept.</li>
        <li><C>on_click</C> is a function inside the props. The same named function, named again, counts as the same.</li>
      </ul>
      <ModuleTable file="37-memo.md" number="14.37" first="Function or method" />
      <H2>What counts as the same props</H2>
      <P>
        The same props are equal ones, as <Link href="/docs/basics/operators/">==</Link> says, at every depth. A
        function inside the props is the one exception: it is the same only when it is the same function value. A
        named function is; a lambda that uses no variable and no <C>self</C>, made again from the same place, is; a
        copy of a lambda is. A lambda that keeps a value, made again, is a new function value, even when the value is
        equal:
      </P>
      <OpTable
        title="Is the second call given the kept result?"
        sample="memo/t-same"
        formHeader="Props"
        resultNote="Each row calls a new memo twice, with the two props in the example, and prints whether the second call was given the kept result."
        rows={[
          ["save, then save", "A named function", "The same function, named twice", "same(save, save)"],
          ["() => 2, made twice", "A lambda that keeps nothing", "Made again from the same place, it is the same", "same(nothing_kept(), nothing_kept())"],
          ["kept, then kept", "A copy", "A copy of one lambda is the same lambda", "same(kept, kept)"],
          ["() => n, made twice", "A lambda that keeps a value", "Each keeps its own n, so it counts as changed", "same(keeping(2), keeping(2))"],
          ["1.5, then 1.5", "Equal numbers", "Equal, as == says", "same_number(1.5, 1.5)"],
          ["NaN, then NaN", "NaN", "NaN never equals itself, so f always runs", "same_number(nan, nan)"],
        ]}
      />
      <P>
        Comparing functions this way is <C>std.memo</C>&apos;s alone. Everywhere else, <C>==</C> on a function, or on a
        value that holds one, is a compile error:
      </P>
      <Ex name="memo/compare.fails" />
      <P>
        That is why <C>std.memo</C> is in the standard library and not a package: comparing two functions as the same
        value needs the compiler, and a package&apos;s <C>==</C> can&apos;t compare them at all.
      </P>
      <H2>One result, shared by copies</H2>
      <ul className={list}>
        <li><strong>One result is kept</strong>, the last one. A call with other props runs <C>f</C> and keeps the new result in its place.</li>
        <li><strong>Copies share what is kept.</strong> A <C>Memo</C> holds a <Link href="/docs/memory/shared-state/">Shared</Link>, so a copy of it, a field holding it, or a task given it, sees the same last result.</li>
      </ul>
      <Ex name="memo/copies" />
      <P>
        Because it holds a <C>Shared</C>, a module constant can&apos;t hold a <C>Memo</C>. Make it in <C>main</C>, or
        where the framework keeps its parts:
      </P>
      <Ex name="memo/module-const.fails" />
      <H2>Tasks and errors</H2>
      <ul className={list}>
        <li><C>f</C> runs outside the lock. Two tasks calling at once with new props may both run <C>f</C>; the result of the one that ends last is kept.</li>
        <li><C>f</C> may do anything a function may, <C>uses</C> and all, but it can&apos;t fail. A function that can fail gives a union or an optional instead.</li>
        <li>Chosen for a maintainer&apos;s review: the names <C>memo.new</C> and <C>m.call</C>; one kept result rather than several; <C>f</C> without errors; and a lambda that keeps nothing, made again, counting as the same function.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={SPEC} label="spec 14.37 · std.memo" />
        <SrcRef file="docs/decisions/0197-std-memo.md" label="decision 0197" />
        <SrcRef file="stdlib/memo/memo.kav" line={18} symbol="pub type Memo" />
        <SrcRef file="stdlib/memo/memo.kav" line={24} symbol="pub fn call" />
        <SrcRef file="stdlib/memo/memo.kav" line={37} symbol="pub fn new" />
      </div>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file={`${TESTS}/a-memo-keeps-the-result-while-props-are-equal.kav`} label="equal props, tested" />
        <SrcRef file={`${TESTS}/a-memo-takes-a-function-named-twice-as-the-same.kav`} label="named functions, tested" />
        <SrcRef file={`${TESTS}/a-memo-takes-a-lambda-keeping-nothing-made-twice-as-the-same.kav`} label="lambdas keeping nothing, tested" />
        <SrcRef file={`${TESTS}/a-memo-takes-a-lambda-keeping-values-made-twice-as-new.kav`} label="lambdas keeping values, tested" />
        <SrcRef file={`${TESTS}/a-memos-copies-share-what-is-kept.kav`} label="copies, tested" />
      </div>
    </>
  ),
};
