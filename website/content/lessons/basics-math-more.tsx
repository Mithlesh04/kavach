import Link from "next/link";
import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { OpTable } from "./operator-tables";
import { Ex, H2, Note, P } from "./parts";

// More of std.math (spec 14.5) and the whole-number methods (spec 14.2):
// the Constants, Logarithms and exponents, and Whole numbers pages.
// A table's Result column is the output of its t-*.kav sample.

export const constantsDoc: LessonDoc = {
  lead: "math.pi, math.e and math.tau, and math.inf and math.nan for infinity and NaN: Floats, to full precision.",
  simple: <>Some numbers come up again and again, such as pi for circles. <C>std.math</C> keeps them ready, so you never type their digits by hand.</>,
  minutes: 2,
  before: ["basics/math"],
  body: (
    <>
      <OpTable
        title="The constants of std.math"
        sample="math/t-constants"
        formHeader="Name"
        rows={[
          ["pi", "Pi", "Half a turn, in radians: a circle's length over its width", "math.pi"],
          ["e", "e", "The base of the natural logarithm, ln", "math.e"],
          ["tau", "Tau", "2 * pi: a whole turn, in radians", "math.tau"],
          ["inf", "Infinity", "Above every other Float", "math.inf"],
          ["-inf", "Minus infinity", "Below every other Float", "-math.inf"],
          ["nan", "Not a number", "What 0.0 / 0.0 gives", "math.nan"],
        ]}
      />
      <P>
        Each is a <C>Float</C>, with all the digits a <C>Float</C> holds. Start the file with <C>use std.math</C>.
        Infinity is a handy start for the smallest so far:
      </P>
      <Ex name="math/inf-start" />
      <P>
        <C>NaN</C> equals nothing, itself included, so test for it with <C>x.is_nan()</C>, never with <C>==</C>. More on both:{" "}
        <Link href="/docs/basics/data-types/float-and-float32/#nan-and-infinities">NaN and infinities</Link>.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/math-tau-inf-and-nan.kav" label="tested" />
        <SrcRef file="tests/conformance/14-standard-library/math-constants-are-full-precision-floats.kav" label="pi and e, tested" />
        <SrcRef file="compiler/kir/src/catalog.rs" line={112} symbol="consts::TAU" label="the constants" />
      </div>
      <H2>Inside a float</H2>
      <P>Four functions look at how a <C>Float</C> is stored, for code that must know how close two floats can be:</P>
      <OpTable
        title="The parts of a Float"
        sample="math/t-float-parts"
        formHeader="Function"
        rows={[
          ["nextafter(x, y)", "Next float", "The next float after x, on the way to y", "math.nextafter(1.0, 2.0)"],
          ["ulp(x)", "Unit in the last place", "The gap from x's size to the next float above it", "math.ulp(1.0)"],
          ["frexp(x)", "Fraction and exponent", "x as fraction * 2 ** exponent, the fraction from 0.5 up to 1.0", "math.frexp(8.0)"],
          ["ldexp(x, exponent)", "Put together", "x * 2 ** exponent, rounded once: it undoes frexp", "math.ldexp(0.5, 4)"],
        ]}
      />
      <P>
        Names from other languages&apos; <C>math</C> that Kavach writes another way are compile errors that say what
        to write: <C>math.isnan(x)</C> is <C>x.is_nan()</C>, <C>math.prod(xs)</C> a <C>fold</C>, and{" "}
        <C>math.fsum(xs)</C> a sum, which adds floats exactly and rounds once:
      </P>
      <Ex name="math/other-names.fails" />
      <SrcRef file="docs/spec/14-standard-library/05-math.md" line={32} label="spec 14.5 · nextafter, ulp, frexp, ldexp" />
    </>
  ),
};

export const logsDoc: LessonDoc = {
  lead: "ln, log10, log2 and log(x, base); exp, exp2; log1p and expm1, exact near zero; erf, erfc, gamma and lgamma.",
  simple: <>A logarithm answers &quot;how many times?&quot;: how many times you double 1 to reach 8 is <C>log2(8.0)</C>, which is 3. The exponent functions go the other way, from the count to the number.</>,
  minutes: 4,
  before: ["basics/math/math-functions"],
  body: (
    <>
      <OpTable
        title="Logarithms and exponents"
        sample="math/t-logs"
        formHeader="Function"
        rows={[
          ["ln(x)", "Natural logarithm", "The power e must be raised to, to give x", "math.ln(math.e)"],
          ["log10(x)", "Logarithm, base 10", "The power 10 must be raised to", "math.log10(1000.0)"],
          ["log2(x)", "Logarithm, base 2", "The power 2 must be raised to", "math.log2(8.0)"],
          ["log(x, base)", "Logarithm, any base", "The power base must be raised to", "math.log(243.0, 3.0)"],
          ["log1p(x)", "ln(1 + x)", "Exact for an x near 0", "math.log1p(1e-20)"],
          ["exp(x)", "Exponential", "e to the power x; ln undoes it", "math.exp(1.0)"],
          ["exp2(x)", "Power of 2", "2 to the power x; log2 undoes it", "math.exp2(10.0)"],
          ["expm1(x)", "exp(x) - 1", "Exact for an x near 0", "math.expm1(1e-20)"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li>Each takes a <C>Float</C> or a <C>Float32</C>, and gives the same type back.</li>
        <li>
          <C>log(x, base)</C> to base 2 or 10 is <C>log2</C> or <C>log10</C> itself. Any other base is{" "}
          <C>ln(x) / ln(base)</C>, two roundings, so it may be one unit in the last place off.
        </li>
        <li><C>ln</C>, <C>log2</C>, <C>log10</C> and <C>log</C> of a number below 0 are <C>NaN</C>, and of 0 minus infinity.</li>
      </ul>
      <H2>Exact near zero</H2>
      <P>
        Interest rates and probabilities are often tiny. Adding one to them loses their digits, as{" "}
        <C>1.0 + 1e-20</C> rounds to <C>1.0</C>. <C>log1p</C> and <C>expm1</C> take the small number itself, so
        they keep every digit:
      </P>
      <Ex name="math/log1p" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/math-logs-and-exponents.kav" label="tested" />
        <SrcRef file="runtime/core/src/math.rs" line={88} symbol="pub fn log(" label="math.rs · log" />
        <SrcRef file="runtime/core/src/math.rs" line={99} symbol="log1p" label="math.rs · log1p" />
      </div>
      <H2>Error function and gamma</H2>
      <P>
        Statistics needs two more. <C>erf</C> is the S-shaped curve behind the bell curve&apos;s chances, from -1 to
        1. <C>gamma</C> carries the factorial to every number: <C>gamma(n + 1.0)</C> is <C>n!</C>:
      </P>
      <OpTable
        title="erf, erfc, gamma, lgamma"
        sample="math/t-special"
        formHeader="Function"
        rows={[
          ["erf(x)", "Error function", "From -1 to 1; erf(0.0) is 0.0", "math.erf(1.0)"],
          ["erfc(x)", "Complementary error function", "1 - erf(x), exact where erf(x) is near 1", "math.erfc(5.0)"],
          ["gamma(x)", "Gamma function", "(x - 1)! for a whole x", "math.gamma(5.0)"],
          ["gamma(x)", "Gamma function", "Infinity above about 171.6: too big for a Float", "math.gamma(200.0)"],
          ["lgamma(x)", "Log of gamma", "ln of gamma's size, which doesn't overflow", "math.lgamma(200.0)"],
        ]}
      />
      <P>
        <C>gamma</C> at a zero is infinity with the zero&apos;s sign, and at a negative whole number <C>NaN</C>. It is
        within a few units in the last place; the others within one.
      </P>
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/math-gamma-at-zeros-and-negative-whole-numbers.kav" label="gamma's edges, tested" />
        <SrcRef file="tests/conformance/14-standard-library/math-erfc-is-exact-far-out.kav" label="erfc, tested" />
        <SrcRef file="runtime/core/src/math.rs" line={119} symbol="gamma" label="math.rs · gamma" />
      </div>
      <Note>
        On the GPU: a <C>gpu fn</C> may call <C>ln</C>, <C>log2</C>, <C>exp</C> and <C>exp2</C>. The rest of this page
        is for the CPU only, as GPUs have no such functions, and a <C>gpu fn</C> that calls one is refused when
        compiling: see <Link href="/docs/speed/gpu/gpu-fn/#math-the-gpu-doesn-t-have">gpu fn</Link>.
      </Note>
    </>
  ),
};

export const wholeMathDoc: LessonDoc = {
  lead: "x.pow(n), checked_pow, is_even, is_odd and the bit counts are methods of whole numbers; std.math adds isqrt, comb, perm, gcd, lcm, factorial and is_prime.",
  simple: <>Whole numbers have their own tools: powers that never round, even or odd, how many of a number&apos;s bits are on, and counting the ways to choose things, as for a lottery ticket.</>,
  minutes: 4,
  before: ["basics/data-types/sized-integers"],
  body: (
    <>
      <OpTable
        title="Methods of whole numbers"
        sample="math/t-int-methods"
        formHeader="Method"
        rows={[
          ["x.pow(n)", "Power", "x ** n, of x's type", "2.pow(10)"],
          ["x.checked_pow(n)", "Power, or none", "none where pow would panic", "Int8(2).checked_pow(7)"],
          ["x.is_even()", "Even", "Whether x is a multiple of 2", "7.is_even()"],
          ["x.is_odd()", "Odd", "Whether it isn't", "(-3).is_odd()"],
          ["x.count_ones()", "Bits on", "How many of x's bits are 1", "UInt8(12).count_ones()"],
          ["x.leading_zeros()", "Zeros on top", "The 0 bits before the highest 1", "UInt8(12).leading_zeros()"],
          ["x.trailing_zeros()", "Zeros below", "The 0 bits after the lowest 1", "UInt8(12).trailing_zeros()"],
        ]}
      />
      <P>
        They are built in: no <C>use</C> needed. Each works on <C>Int</C> and the sized whole numbers,{" "}
        <C>Int8</C> to <C>UInt64</C>.
      </P>
      <H2>Powers</H2>
      <P>
        <C>x.pow(n)</C> is <C>x ** n</C>, with <C>n</C> of <C>x</C>&apos;s type. It panics when the result doesn&apos;t fit,
        as all whole-number arithmetic does, or when <C>n</C> is negative. <C>checked_pow</C> gives <C>none</C> then:
      </P>
      <Ex name="math/pow-past.panics" />
      <P>A float has no <C>pow</C> method. It has <C>math.pow(x, y)</C> and <C>**</C> instead:</P>
      <Ex name="math/float-pow.fails" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/number-pow-and-checked-pow.kav" label="tested" />
        <SrcRef file="tests/conformance/14-standard-library/number-pow-past-its-type-panics.kav" label="past its type, tested" />
        <SrcRef file="tests/conformance/14-standard-library/number-pow-is-for-whole-numbers.kav" label="floats, tested" />
        <SrcRef file="compiler/checker/src/builtin_methods.rs" line={139} symbol="checked_pow" label="checked_pow" />
      </div>
      <H2>Counting bits</H2>
      <P>
        The bit counts look at all of the type&apos;s bits: 8 for a <C>UInt8</C>, 64 for an <C>Int</C>. A negative
        number counts in two&apos;s complement, so <C>(-1).count_ones()</C> is 64. For 0, the zeros on top and below
        are the whole width. They answer questions such as how many switches are on, or how many bits a number needs:
      </P>
      <Ex name="math/bits" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/number-even-odd-and-bit-counts.kav" label="tested" />
        <SrcRef file="runtime/core/src/math.rs" line={167} symbol="bit_count" label="math.rs · bit_count" />
      </div>
      <H2>std.math for whole numbers</H2>
      <OpTable
        title="Functions of Ints"
        sample="math/t-whole"
        formHeader="Function"
        rows={[
          ["isqrt(n)", "Whole square root", "The largest whole number whose square is at most n", "math.isqrt(17)"],
          ["comb(n, k)", "Combinations", "The ways to choose k of n things, in any order", "math.comb(5, 2)"],
          ["perm(n, k)", "Permutations", "The ways to choose k of n things, in order", "math.perm(5, 2)"],
          ["comb(n, k)", "Combinations", "none when the count doesn't fit in an Int", "math.comb(67, 33)"],
          ["gcd(a, b)", "Greatest common divisor", "The largest number dividing both", "math.gcd(12, 18)"],
          ["lcm(a, b)", "Least common multiple", "The smallest number both divide", "math.lcm(4, 6)"],
          ["factorial(n)", "Factorial", "n!, for n from 0 to 20", "math.factorial(5)"],
          ["is_prime(n)", "Prime", "Whether n is a prime number", "math.is_prime(97)"],
        ]}
      />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>comb</C>, <C>perm</C> and <C>lcm</C> give an <C>Int?</C>: <C>none</C> when the result doesn&apos;t fit in an <C>Int</C>. <C>comb</C> and <C>perm</C> are 0 when <C>k</C> is above <C>n</C>.</li>
        <li><C>isqrt</C> works in whole numbers, so it is exact for every <C>Int</C>, even past the 53 bits a <C>Float</C> holds exactly.</li>
        <li><C>gcd(0, 0)</C> is <C>0</C>, and <C>lcm(0, n)</C> is <C>0</C>.</li>
        <li>A negative argument, or a <C>factorial</C> past 20, breaks a contract: a panic.</li>
      </ul>
      <P>
        When the arguments are known while compiling, a call that breaks a contract always fails, so it is a compile
        error. The same call with a value worked out while running panics:
      </P>
      <Ex name="math/known-contract.fails" />
      <P>
        The names in the table are the parameters&apos; names, so a call may name its arguments, as any call may:
      </P>
      <Ex name="math/named" />
      <P><C>round</C>&apos;s places can&apos;t be negative, so a known <C>-1</C> is a compile error too:</P>
      <Ex name="math/round-places.fails" />
      <P>A result that may be <C>none</C> is read with <C>if let</C>:</P>
      <Ex name="math/lottery" />
      <div className="flex flex-wrap gap-2.5">
        <SrcRef file="tests/conformance/14-standard-library/math-isqrt-comb-and-perm.kav" label="tested" />
        <SrcRef file="tests/conformance/14-standard-library/math-comb-and-perm-past-int-are-none.kav" label="past Int, tested" />
        <SrcRef file="tests/conformance/14-standard-library/math-isqrt-of-a-negative-number-panics.kav" label="negative, tested" />
        <SrcRef file="stdlib/math/math.kav" line={61} symbol="isqrt" label="math.kav · isqrt" />
        <SrcRef file="stdlib/math/math.kav" line={83} symbol="comb" label="math.kav · comb" />
        <SrcRef file="docs/spec/14-standard-library/05-math.md" line={46} label="spec 14.5 · known arguments" />
      </div>
    </>
  ),
};
