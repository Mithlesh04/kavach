import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { Ex, H2, Note, P } from "./parts";
import { Limits } from "./limits";

// ---------- GPU › gpu fn ----------
//
// Spec 15.1: what a gpu fn may use. Split from speed-gpu.tsx, which was
// near the 500-line limit.


export const gpuFnDoc: LessonDoc = {
  lead: "A gpu fn uses only what a GPU can do: 32-bit numbers and Bool, arithmetic, if, loops and other gpu fns. Anything else is a compile error that names it.",
  simple: <>A GPU&apos;s many helpers work only with plain numbers, like a room of people with calculators, cut off from the outside world. A <C>gpu fn</C> may use only what they can do, and Kavach checks this before the program runs.</>,
  minutes: 4,
  body: (
    <>
      <Ex name="gpu/rules" />
      <div className="overflow-x-auto">
        <table className="w-full border-collapse text-[15px]">
          <thead>
            <tr className="border-b border-line text-left text-soft">
              <th className="py-2 pr-4 font-bold">Allowed</th>
              <th className="py-2 pr-4 font-bold">Not allowed</th>
              <th className="py-2 font-bold">Why</th>
            </tr>
          </thead>
          <tbody>
            {[
              ["Float32, Int32, UInt32, Bool", "Float, Int and other 64-bit types", "GPUs compute 32-bit numbers fast: consumer NVIDIA GPUs run 64-bit floats at 1/64 of the speed, and WebGPU's shading language has none"],
              ["those types, and records and tuples of 1 to 16 of them, as parameters and result", "text, lists, dicts, pointers", "each GPU thread holds a few fixed-size numbers; it can't make or grow a value in memory"],
              ["const, let, =, if/else, while, for over 0..n, return", "for over a list, match, try, recursion", "a GPU has no call stack, and nothing a thread could loop over but its own numbers"],
              ["+ - * / %, comparisons, and, or, not; & | ^ ~ << >> on whole numbers; ** on Float32", "print, debug, capabilities (files, network, AI)", "thousands of threads run at once, cut off from the outside world"],
              ["Float32(n), Int32(x); abs, min, max, clamp, as methods or math.abs(x) …; math.sqrt, floor, ceil, round, trunc, sign, pow, fma, sin, cos, tan, asin, acos, atan, atan2, to_radians, to_degrees, sinh, cosh, tanh, asinh, acosh, atanh, exp, exp2, ln, log2, smoothstep, mix; std.vec's Float32 types; on a random.Key: fold with a UInt32, uniform and normal of Float32", "a function that isn't a gpu fn, other std modules, math that is for the CPU only", "the compiler can only translate what it has checked follows these rules"],
            ].map(([ok, no, why]) => (
              <tr key={ok} className="border-b border-line align-top">
                <td className="py-2 pr-4"><C>{ok}</C></td>
                <td className="py-2 pr-4 text-muted">{no}</td>
                <td className="py-2 text-muted">{why}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <P>
        Inside a <C>gpu fn</C>, a number with no other type is 32-bit: <C>const k = 1.5</C> is a <C>Float32</C>. Called
        directly, as in <C>brighten(0.2, 0.1)</C>, it runs on the CPU like any function. Each rule is checked when compiling:
      </P>
      <Ex name="gpu/float64.fails" />
      <Ex name="gpu/print.fails" />
      <P>Calling a plain function from a <C>gpu fn</C> is refused, and the message says whether that function could be one. This one could:</P>
      <Ex name="gpu/plain-call.fails" />
      <P>This one can&apos;t, and the message says why:</P>
      <Ex name="gpu/plain-print.fails" />
      <Ex name="gpu/list.fails" />
      <Note>So a <C>gpu fn</C> can never fail on the GPU in a way it couldn&apos;t on the CPU.</Note>
      <H2>Math the GPU doesn&apos;t have</H2>
      <P>
        Some of <C>std.math</C> is for the CPU only, as the GPU&apos;s shading language has no such function:{" "}
        <C>log</C>, <C>log10</C>, <C>log1p</C>, <C>expm1</C>, <C>erf</C>, <C>erfc</C>, <C>gamma</C>, <C>lgamma</C>,{" "}
        <C>cbrt</C>, <C>hypot</C>, <C>remainder</C>, <C>copysign</C>, <C>round(x, places)</C> and <C>round(x, even: true)</C>. A <C>gpu fn</C> that
        calls one is refused, and the message names it. Here <C>math.log2(x)</C> does the job:
      </P>
      <Ex name="gpu/cpu-only-math.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/15-gpu/gpu-fn-has-no-log1p.kav" label="tested" />
        <SrcRef file="compiler/checker/src/std_math.rs" line={54} symbol="CPU_ONLY" label="the CPU-only list" />
        <SrcRef file="compiler/checker/src/gpu_walk.rs" line={341} symbol="for the CPU only" label="the error" />
      </div>
      <H2>Random numbers from a key</H2>
      <P>
        A <C>gpu fn</C> may draw from a <Link href="/docs/standard-library/random-numbers/keys/">random key</Link>:{" "}
        <C>key.fold(i)</C> with a <C>UInt32</C>, then <C>key.uniform&lt;Float32&gt;()</C> and{" "}
        <C>key.normal&lt;Float32&gt;()</C>. They give the CPU&apos;s bits, so noise made on the GPU is the noise the
        CPU would make. A key is a record of two <C>UInt32</C>s, so it is passed in as its two words:
      </P>
      <Ex name="gpu/key" />
      <P><C>fold</C> takes a <C>UInt32</C> there, and the message says to convert another number:</P>
      <Ex name="gpu/key-fold.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/15-gpu/gpu-fn-draws-from-a-key.kav" label="keys on the GPU, tested" />
        <SrcRef file="tests/conformance/15-gpu/gpu-fn-folds-a-key-with-a-uint32.kav" label="fold with a UInt32, tested" />
        <SrcRef file="docs/spec/15-gpu/01-gpu-fn.md" label="spec 15.1 · what a gpu fn may use" />
      </div>
      <H2>An inverse, or a fallback</H2>
      <P>
        A <C>gpu fn</C> has no optional values, with one exception: <C>m.inverse() ?? fallback</C> on a{" "}
        <Link href="/docs/standard-library/vectors/">Mat3 or Mat4</Link> of <C>Float32</C>. The GPU works out{" "}
        <C>m</C>&apos;s determinant. When it isn&apos;t 0, the result is the inverse; when it is, the result is{" "}
        <C>fallback</C>, worked out only then. Lighting needs it to turn a model&apos;s normals the right way:
      </P>
      <Ex name="gpu/inverse" />
      <P>
        A scaling by 0 can&apos;t be undone, so the middle item gets the identity. <C>m.inverse()</C> alone, or any
        other <C>??</C>, is a compile error in a <C>gpu fn</C>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/15-gpu/01-gpu-fn.md" line={34} label="spec 15.1 · an inverse or a fallback" />
        <SrcRef file="compiler/checker/src/gpu_walk.rs" line={260} symbol="inverse" label="the check" />
        <SrcRef file="tests/conformance/15-gpu/gpu-fn-inverse-or-a-fallback.kav" label="tested" />
        <SrcRef file="tests/conformance/15-gpu/gpu-fn-inverse-needs-a-fallback.kav" label="a fallback needed, tested" />
      </div>
      <H2>Your own type, with [ ]</H2>
      <P>
        A type of yours with <Link href="/docs/types/operators-for-your-types/">Index</Link> can be read
        with <C>v[k]</C> in a <C>gpu fn</C>, when its <C>index</C> method follows these rules too. A{" "}
        <C>require</C> that fails there panics with the CPU&apos;s message and line:
      </P>
      <Ex name="gpu/own-index" />
      <P>A method that doesn&apos;t fit is refused, and the message says why. This one takes an <C>Int</C>, which has 64 bits:</P>
      <Ex name="gpu/own-index.fails" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>v[#k]</C>, counting from the end, doesn&apos;t work there: it needs the length, an <C>Int</C>.</li>
        <li>A type with more than one <C>Index</C> can&apos;t be read this way in a <C>gpu fn</C>.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/15-gpu/04-slicing-on-the-gpu.md" line={20} symbol="A program's own `Index` in a `gpu fn`." label="spec 15.4 · your own Index" />
        <SrcRef file="tests/conformance/15-gpu/gpu-fn-reads-a-types-own-index.kav" label="tested" />
        <SrcRef file="tests/conformance/15-gpu/gpu-fn-own-index-must-fit-a-gpu-fn.kav" label="must fit, tested" />
        <SrcRef file="tests/conformance/15-gpu/gpu-fn-own-index-require-panics.kav" label="require, tested" />
      </div>
      <H2>Limits and sizes</H2>
      <Limits id="gpu" />
    </>
  ),
};
