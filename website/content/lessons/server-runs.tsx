import { SrcRef } from "@/components/src-ref";
import { fileTables } from "@/lib/spec-tables";
import { P } from "./parts";
import { Table } from "./spec-table";

// Fair races whose cell on the charts' laptop is still "to measure", as the
// Linux server ran them (2026-12-09). Read from the benchmark files at build
// time: no number is typed here.

const LOOPS = "benchmarks/loops/README.md";
const SWEEP = "benchmarks/sweep.md";

/** The columns `names` of the table of `file` that has them all, for the rows `keep` says yes to. */
function pick(file: string, names: string[], keep: (cell: (name: string) => string) => boolean): string[][] {
  const table = fileTables(file).find((t) => names.every((n) => t.header.includes(n)));
  if (!table) throw new Error(`${file}: no table with the columns ${names.join(", ")}`);
  const at = (row: string[]) => (name: string) => row[table.header.indexOf(name)];
  const rows = table.rows.filter((r) => keep(at(r)));
  if (!rows.length) throw new Error(`${file}: no rows to show`);
  return rows.map((r) => names.map(at(r)));
}

/** `loop` on the server, on one core each and on 8 cores each. */
export function LoopOnServer() {
  const rows = pick(LOOPS, ["Benchmark", "After ms", "C++ ms", "Ratio after"], (c) => c("Benchmark").startsWith("`loop`"));
  return (
    <>
      <P>
        The same race on a Linux server, with both sides on one core, then both on 8 cores. A ratio below 1 means
        Kavach is faster. The server also ran other jobs, so compare within a row:
      </P>
      <Table header={["Race", "Kavach, ms", "C++, ms", "Kavach ÷ C++"]} rows={rows} wrapFirst />
      <div><SrcRef file={LOOPS} label="the server's runs, with the settings" /></div>
    </>
  );
}

/** The two biggest sorts on the server, on one core each. */
export function BigSortsOnServer() {
  const big = ["`sort@tens-of-millions`", "`sort@hundreds-of-millions`"];
  const rows = pick(SWEEP, ["Benchmark", "Kavach", "C++", "Kavach / C++", "Cores"], (c) => big.includes(c("Benchmark")) && c("Cores") === "1");
  return (
    <>
      <P>
        The two biggest sorts still wait for Kavach&apos;s one-core time on this machine. A Linux server has run them
        with both sides on the same one core. It also ran other jobs, so compare within a row:
      </P>
      <Table header={["Race", "Kavach, ms", "C++, ms", "Kavach ÷ C++"]} rows={rows.map((r) => r.slice(0, 4))} wrapFirst />
      <div><SrcRef file={SWEEP} label="every suite on the server" /></div>
    </>
  );
}
