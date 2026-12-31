import { C } from "@/components/inline-code";
import { SrcRef } from "@/components/src-ref";
import type { LessonDoc } from "@/lib/chapter";
import { fileTables } from "@/lib/spec-tables";
import { Ex, H2, P } from "./parts";
import { Table } from "./spec-table";

// ---------- Tensors: shapes in types ----------
//
// Spec 14.33.1: dims: and shape: in a tensor's type, checked while compiling.

const SHAPES = "docs/spec/14-standard-library/33-tensor/01-shapes-in-types.md";
const worked = fileTables(SHAPES).find((t) => t.header.join("|") === "Written|The result's type says")!;

export const tensorShapesDoc: LessonDoc = {
  lead: "Tensor<Float, dims: 2> has exactly two dimensions, and Tensor<Float, shape: [3, 4]> exactly that shape. A shape that can't fit is a compile error.",
  simple: <>A tensor&apos;s shape says how many rows and columns it has. When the type says the shape, the compiler can tell before the program runs that two grids can&apos;t be multiplied, as a carpenter sees that a board is too short before cutting it.</>,
  minutes: 5,
  before: ["standard-library/tensors"],
  body: (
    <>
      <P>
        <C>Tensor&lt;Float&gt;</C> has any number of dimensions. <C>dims: 2</C> asks for exactly two, and{" "}
        <C>shape: [2, 3]</C> for exactly that shape. What a type says is checked while compiling; what it leaves out,
        while the program runs:
      </P>
      <Ex name="tensor/shape-in-type" />
      <ul className="m-0 flex list-disc flex-col gap-1.5 pl-5">
        <li><C>tensor.ones&lt;Float&gt;([2, 3])</C> has the shape <C>[2, 3]</C> in its type, so <C>x @ w</C> is known to be <C>[2, 3]</C>.</li>
        <li>A tensor whose type says more goes where one that says less is asked for: a shape where <C>dims</C> is, either where a plain <C>Tensor&lt;T&gt;</C> is.</li>
        <li>The other way takes <C>try</C>: <C>try Tensor&lt;Float, dims: 2&gt;(t)</C> fails with a <C>SizeError</C> when <C>t</C> has another number of dimensions.</li>
        <li><C>t.broadcast_to([2, 3])</C> repeats a tensor to a shape, by the rules of broadcasting.</li>
      </ul>
      <H2>Shapes that can&apos;t fit</H2>
      <P>When both shapes are known and can never fit, the compiler says so, with the words the panic would have used:</P>
      <Ex name="tensor/matmul-shapes.fails" />
      <P>A function that asks for two dimensions refuses a tensor of one:</P>
      <Ex name="tensor/dims-mismatch.fails" />
      <P>
        A size that is a parameter, or known only while running, is never an error while compiling: the operation
        checks it when it runs.
      </P>
      <H2>What each call&apos;s result says</H2>
      <P>The checker knows these rules for <C>std.tensor</C>&apos;s own operations:</P>
      <Table header={worked.header} rows={worked.rows} />
      <SrcRef file={SHAPES} label="spec 14.33.1 · shapes in types" />
    </>
  ),
};
