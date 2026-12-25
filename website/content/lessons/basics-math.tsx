import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { OpTable } from "./operator-tables";
import { Ex, H2, P } from "./parts";
import { ModuleTable } from "./spec-table";

// std.math (spec 14.5): the Math page, Math functions, Rounding and Exact
// numbers. Constants, logarithms and whole numbers: basics-math-more.tsx.
// A table's Result column is the output of its t-*.kav sample.

export const mathDoc: LessonDoc = {
  lead: "std.math has square roots, powers, logarithms, rounding, pi and more.",
  simple: <><C>std.math</C> is like a toolbox of ready-made calculations, such as square roots and rounding. You open it once at the top of your file with <C>use std.math</C>, then pick the tool you need.</>,
  minutes: 3,
  before: ["basics/operators"],
  body: (
    <>
      <Ex name="math/functions" />
      <P>Start the file with <C>use std.math</C>, then call each function as <C>math.name(…)</C>.</P>
      <P>
        A whole number written in the code fits the functions of floats: <C>math.sqrt(4)</C>. An <C>Int</C> variable
        doesn&apos;t, so convert it. Why: <Link href="/docs/basics/data-types/mixing-numbers/">Mixing numbers</Link>.
      </P>
      <Ex name="math/whole-written" />
      <SrcRef file="docs/spec/14-standard-library/05-math.md" label="spec 14.5 · whole numbers" />
    </>
  ),
};

export const mathFunctionsDoc: LessonDoc = {
  lead: "sqrt, pow, the angle and hyperbolic functions, cbrt, hypot, abs, min, max, clamp, sign and copysign: std.math's functions of numbers.",
  simple: <>These are the buttons of a scientific calculator, ready to use in code. Each one takes numbers and gives back an answer, such as the square root of a number.</>,
  minutes: 4,
  body: (
    <>
      <Ex name="math/functions" />
      <H2>Angles</H2>
      <P>
        <C>sin</C>, <C>cos</C> and <C>tan</C> take an angle in radians: a full turn is <C>math.tau</C>, which is{" "}
        <C>2.0 * math.pi</C>. <C>atan2(y, x)</C> goes back, from a point to its angle:
      </P>
      <Ex name="math/angles" />
      <P>
        <C>math.to_radians(x)</C> turns degrees into radians, and <C>math.to_degrees(x)</C> turns them back, each
        by one multiplication, so you never write <C>pi / 180</C> by hand:
      </P>
      <Ex name="math/degrees" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>asin</C> and <C>acos</C> of a number past -1 to 1 is <C>NaN</C>: no angle has that sine.</li>
        <li><C>exp(x)</C> is <C>e</C> to the power <C>x</C>, and <C>ln</C> undoes it.</li>
        <li>Each works for <C>Float</C> and <C>Float32</C>, and in a <C>gpu fn</C>.</li>
        <li>
          <C>sqrt</C>, <C>floor</C>, <C>ceil</C>, <C>round</C>, <C>to_radians</C> and <C>to_degrees</C> are exact.
          The others are Kavach&apos;s own code, the same on every system, so each gives the same bits everywhere,
          within one unit in the last place. See{" "}
          <Link href="/docs/basics/data-types/float-and-float32/">Float and Float32</Link>.
        </li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/math-angles-exp-and-ln.kav" label="angles, tested" />
        <SrcRef file="tests/conformance/14-standard-library/math-degrees-and-radians.kav" label="degrees and radians, tested" />
      </div>
      <H2>Hyperbolic functions</H2>
      <P>
        <C>sinh</C>, <C>cosh</C> and <C>tanh</C> are built from <C>exp</C>: <C>sinh(x)</C> is{" "}
        <C>(exp(x) - exp(-x)) / 2</C>. A hanging chain has the shape of <C>cosh</C>, and <C>tanh</C> squeezes any
        number into -1 to 1, as neural networks do:
      </P>
      <OpTable
        title="sinh … atanh"
        sample="math/t-hyperbolic"
        formHeader="Function"
        rows={[
          ["sinh(x)", "Hyperbolic sine", "(exp(x) - exp(-x)) / 2", "math.sinh(1.0)"],
          ["cosh(x)", "Hyperbolic cosine", "(exp(x) + exp(-x)) / 2, never below 1", "math.cosh(0.0)"],
          ["tanh(x)", "Hyperbolic tangent", "sinh over cosh: nears 1 and -1 far out", "math.tanh(50.0)"],
          ["asinh(x)", "Its inverse", "The x whose sinh is the number", "math.asinh(math.sinh(1.0))"],
          ["acosh(x)", "Its inverse", "The x, not below 0, whose cosh is the number", "math.acosh(1.0)"],
          ["atanh(x)", "Its inverse", "The x whose tanh is the number", "math.atanh(0.5)"],
        ]}
      />
      <P>
        <C>acosh</C> of a number below 1, and <C>atanh</C> of one past -1 to 1, is <C>NaN</C>; <C>atanh(1.0)</C> is
        infinity. Each works for <C>Float</C> and <C>Float32</C>, and in a <C>gpu fn</C>.
      </P>
      <SrcRef file="tests/conformance/14-standard-library/math-hyperbolic-functions.kav" label="tested" />
      <H2>Roots, logarithms and more</H2>
      <Ex name="math/more" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>hypot(x, y)</C> is <C>sqrt(x * x + y * y)</C>, without the squares overflowing or vanishing on the way.</li>
        <li><C>remainder(x, y)</C> is <C>x - n * y</C>, with <C>n</C> the whole number nearest <C>x / y</C>, so it lies between <C>-y / 2</C> and <C>y / 2</C>. <C>%</C> keeps <C>x</C>&apos;s sign instead.</li>
        <li>Every logarithm, <C>erfc</C> and <C>lgamma</C>: <Link href="/docs/basics/math/logarithms-and-exponents/">Logarithms and exponents</Link>.</li>
        <li><C>x.fract()</C> is a method, not in <C>std.math</C>: <C>x - math.floor(x)</C>, as in GPU shaders, on the CPU and in a <C>gpu fn</C> alike.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/math-roots-logs-and-gamma.kav" label="roots and logs, tested" />
        <SrcRef file="tests/conformance/14-standard-library/fract-is-the-part-above-the-floor.kav" label="fract, tested" />
      </div>
      <H2>Smooth steps, for graphics</H2>
      <P>
        <C>math.smoothstep(edge0, edge1, x)</C> goes from 0 at <C>edge0</C> to 1 at <C>edge1</C>, easing in and out.{" "}
        <C>math.mix(a, b, t)</C> is the point <C>t</C> of the way from <C>a</C> to <C>b</C>. Both take{" "}
        <C>Float32</C>, as in GPU shaders, and work on the CPU and in a <C>gpu fn</C> alike:
      </P>
      <Ex name="math/smooth" />
      <P><C>math.fwidth(x)</C>, how fast a value changes from one pixel to the next, works only in a <C>gpu fragment fn</C>.</P>
      <H2>Smaller, larger, between</H2>
      <P>
        <C>x.abs()</C>, <C>x.min(y)</C>, <C>x.max(y)</C> and <C>x.clamp(lo, hi)</C> are methods of every number,
        built in. <C>std.math</C> has each as a function too, for those who write <C>abs(x)</C> in other languages:
      </P>
      <OpTable
        title="abs, min, max, clamp"
        sample="math/t-size"
        formHeader="Function"
        rows={[
          ["abs(x)", "Absolute value", "x without its sign; the method x.abs()", "math.abs(-3)"],
          ["min(a, b)", "Smaller", "The smaller of the two; the method a.min(b)", "math.min(2.5, 1.0)"],
          ["max(a, b)", "Larger", "The larger of the two; the method a.max(b)", "math.max(-2, -5)"],
          ["clamp(x, lo, hi)", "Between", "x kept from lo to hi; the method x.clamp(lo, hi)", "math.clamp(15, 0, 10)"],
        ]}
      />
      <P>
        The function and the method are the same in every way: for every number type, <C>Int</C>, the sized whole
        numbers, <C>Float</C>, <C>Float32</C> and <C>Decimal</C>, keeping the type, and with the same overflow,{" "}
        <C>NaN</C> and contracts. A <C>gpu fn</C> may call either. <C>clamp</C> keeps <C>x</C> between <C>lo</C> and{" "}
        <C>hi</C>, and <C>lo</C> above <C>hi</C> breaks its contract: a panic. Bounds the compiler knows, as here,
        always break it, so that is a compile error:
      </P>
      <Ex name="math/clamp-order.fails" />
      <P>With a float, a <C>NaN</C> on either side gives <C>NaN</C>, as IEEE 754 says, so a lost value is never hidden:</P>
      <Ex name="math/nan-min-max" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/math-abs-min-max-clamp-are-the-methods.kav" label="as functions, tested" />
        <SrcRef file="tests/conformance/14-standard-library/math-abs-of-the-smallest-int8-panics.kav" label="overflow, tested" />
        <SrcRef file="tests/conformance/14-standard-library/min-max-and-clamp-give-nan-for-nan.kav" label="NaN, tested" />
        <SrcRef file="tests/conformance/14-standard-library/clamp-with-lo-above-hi-panics.kav" label="lo above hi, tested" />
        <SrcRef file="compiler/checker/src/std_math.rs" line={98} symbol="math_method" label="the functions are the methods" />
      </div>
      <H2>Signs</H2>
      <P>
        <C>math.sign(x)</C> tells which side of zero a float is on. <C>math.copysign(x, y)</C> gives <C>x</C>&apos;s
        size with <C>y</C>&apos;s sign, such as a speed turned the way a push goes:
      </P>
      <OpTable
        title="sign and copysign"
        sample="math/t-signs"
        formHeader="Function"
        rows={[
          ["sign(x)", "Sign", "-1.0 below zero", "math.sign(-5.0)"],
          ["sign(x)", "Sign", "1.0 above zero", "math.sign(0.25)"],
          ["sign(x)", "Sign", "0.0 for both zeros, as in GPU shaders", "math.sign(-0.0)"],
          ["copysign(x, y)", "Copy the sign", "x's size with y's sign", "math.copysign(3.0, -1.0)"],
          ["copysign(x, y)", "Copy the sign", "A zero's sign counts too", "math.copysign(3.0, -0.0)"],
        ]}
      />
      <P>
        <C>sign</C> of <C>NaN</C> is <C>NaN</C>. Both are exact, and work for <C>Float</C> and <C>Float32</C>.{" "}
        <C>sign</C> works in a <C>gpu fn</C>; <C>copysign</C> is for the CPU only.
      </P>
      <SrcRef file="tests/conformance/14-standard-library/math-trunc-sign-and-copysign.kav" label="tested" />
      <ModuleTable file="05-math.md" number="14.5" first="Name" />
    </>
  ),
};

export const roundingDoc: LessonDoc = {
  lead: "floor rounds down, ceil up, round to the nearest with halves away from zero, trunc toward zero, and round(x, places) to a number of digits. With even: true, a half goes to the even neighbour.",
  simple: <>Rounding turns a number with a fraction into a simpler one, like a shop rounding a price to the nearest euro. You choose the direction: always down, always up, or to the nearest.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="math/rounding" />
      <OpTable
        title="Every way to round"
        sample="math/t-rounding"
        formHeader="Function"
        rows={[
          ["floor(x)", "Round down", "The whole number at or below x", "math.floor(-2.7)"],
          ["ceil(x)", "Round up", "The whole number at or above x", "math.ceil(-2.7)"],
          ["round(x)", "Round", "The nearest whole number; a half goes away from zero", "math.round(-2.5)"],
          ["trunc(x)", "Cut off", "x with its digits after the point dropped, toward zero", "math.trunc(-2.7)"],
          ["round(x, places)", "Round to places", "places digits after the point", "math.round(3.14159, 2)"],
          ["round(x, even: true)", "Round halves to even", "The nearest whole number; a half goes to the even one", "math.round(-2.5, even: true)"],
          ["Int(x)", "To an Int", "A whole Int, the fraction cut off", "Int(-2.7)"],
        ]}
      />
      <P>
        All but <C>Int(x)</C> give a float back, of <C>x</C>&apos;s type. <C>trunc</C> and <C>floor</C> differ only
        below zero.
      </P>
      <H2>To a number of places</H2>
      <P>
        <C>math.round(x, places)</C> rounds to <C>places</C> digits after the point, a half away from zero. It rounds
        the exact value the float holds. A float holds most decimals only nearly, so a half you see may not be one:
      </P>
      <Ex name="math/round-places" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>2.675</C> is held as a little less, so it rounds to <C>2.67</C>.</li>
        <li>A <Link href="/docs/basics/data-types/decimal/">Decimal</Link> holds the amount as written, so <C>price.round(2)</C> is <C>2.68</C>. Use one for money.</li>
        <li><C>places</C> below 0 panics, as for a <C>Decimal</C>.</li>
        <li>The result is a number, so its zeros at the end aren&apos;t kept. To show <C>4.50</C>, write <C>price.text(places: 2)</C>: see <Link href="/docs/basics/strings/numbers-as-text/">Numbers as text</Link>.</li>
        <li>It is for the CPU only: a <C>gpu fn</C> can call <C>math.round(x)</C>, but not with <C>places</C> or <C>even:</C> (below).</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/math-round-to-places.kav" label="tested" />
        <SrcRef file="tests/conformance/14-standard-library/math-round-to-negative-places-panics.kav" label="negative places, tested" />
        <SrcRef file="tests/conformance/14-standard-library/math-trunc-sign-and-copysign.kav" label="trunc, tested" />
        <SrcRef file="runtime/core/src/math/places.rs" line={16} symbol="round_to" label="places.rs" />
      </div>
      <H2>Halves to the even neighbour</H2>
      <P>
        <C>math.round(x, even: true)</C> rounds a half to the even neighbour instead, the bankers&apos; rule, as{" "}
        <C>d.round_even(places)</C> rounds a <C>Decimal</C>. Over many numbers, halves then go up as often as down, so
        a total doesn&apos;t drift. It takes <C>places</C> too:
      </P>
      <Ex name="math/round-even" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>even: false</C>, the default, rounds a half away from zero.</li>
        <li>It too rounds the exact value the float holds, so only a half the float holds exactly is a tie: <C>0.125</C> is one, <C>2.675</C> isn&apos;t.</li>
        <li>It is for the CPU only: a <C>gpu fn</C> that calls it is a compile error, as the GPU&apos;s language has no such function.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="docs/spec/14-standard-library/05-math.md" label="spec 14.5 · round(x, even: true)" />
        <SrcRef file="compiler/kir/src/rt_op/ops/text.ops" line={49} symbol="math.round" />
        <SrcRef file="tests/conformance/14-standard-library/math-round-half-to-even.kav" label="tested" />
        <SrcRef file="tests/conformance/15-gpu/gpu-fn-has-no-round-half-to-even.kav" label="not in a gpu fn, tested" />
      </div>
    </>
  ),
};

export const exactDoc: LessonDoc = {
  lead: "Numbers written in the code are worked out exactly, so 0.1 + 0.2 == 0.3 is true; math.fma rounds a multiply and an add once.",
  simple: <>When you type numbers straight into your code, Kavach works them out the way you would on paper, with no tiny errors. Numbers worked out while the program runs are different, and this page shows what to do with those.</>,
  minutes: 3,
  body: (
    <>
      <Ex name="math/exact" />
      <P>
        The compiler works out <C>0.1 + 0.2</C> exactly and rounds once. That holds for number literals written in
        one expression. A name holds a value already rounded, even a <C>const</C> one: <C>b + 0.2</C> is worked out
        as <C>a + 0.2</C> is. Values computed while the program runs are rounded at each step, as on every
        computer: compare those with <C>near</C>, or use <Link href="/docs/basics/data-types/decimal/">Decimal</Link>.
      </P>
      <H2>One rounding: fma</H2>
      <P>
        <C>a * b + c</C> is rounded twice while the program runs: after the multiply, and after the add.{" "}
        <C>math.fma(a, b, c)</C>, the processor&apos;s fused multiply-add, works out the same sum exactly and rounds
        once. So it keeps a tiny difference the two steps lose:
      </P>
      <Ex name="math/fma" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>The result is ten times the error in the float <C>0.1</C>, which is held a little above one tenth.</li>
        <li>Careful sums, such as long dot products and polynomials, use it to keep their last digits.</li>
        <li>Of two <C>Float32</C>s, it rounds once, straight to a <C>Float32</C>, not first to a <C>Float</C>.</li>
        <li>It works in a <C>gpu fn</C>, where the GPU may round twice. The <Link href="/docs/errors/watching-for-nan/">NaN watch</Link> watches it like any other sum.</li>
      </ul>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/math-fma-rounds-once.kav" label="tested" />
        <SrcRef file="tests/conformance/14-standard-library/math-fma-of-float32-rounds-once.kav" label="Float32, tested" />
        <SrcRef file="runtime/core/src/math.rs" line={181} symbol="fma" label="math.rs" />
      </div>
      <P>
        More number traps of other languages, and what Kavach does instead:{" "}
        <Link href="/docs/start/classic-mistakes-fixed/">Classic Mistakes, Fixed</Link>.
      </P>
    </>
  ),
};
