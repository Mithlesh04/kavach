// Runs a WASI (preview 1) program: standard input from a byte array,
// standard output and error collected into text or handed over as they are
// written. Just enough of WASI for the playground engine (decisions 0078
// and 0170): arguments, the clock, waiting, and a folder in memory
// (wasi-fs.ts). Anything else it asks for answers "not supported".

import { E, MemFolder, fsCalls, type Calls } from "./wasi-fs";

/** `trap` says why the engine stopped when it crashed (a Rust panic, no memory, or too deep a recursion). */
export type WasiResult = { stdout: string; stderr: string; exit: number; cut: boolean; trap?: string };

export type WasiOptions = {
  /** The program's arguments, its own name first. */
  args?: string[];
  /** Files in the program's folder, "/" (descriptor 3), by name. */
  files?: Record<string, string>;
  /** Called with each piece the program writes to 1 or 2, as it is written. */
  onWrite?: (fd: 1 | 2, bytes: Uint8Array) => void;
  /** Output stops the run past this many bytes; the result says it was cut. */
  maxOutput?: number;
};

const sleeper = typeof SharedArrayBuffer === "function" ? new Int32Array(new SharedArrayBuffer(4)) : null;

/** Waits `ms`, blocking: the program's thread is this one. */
function waitBlocking(ms: number) {
  if (ms <= 0) return;
  // Atomics.wait needs shared memory, which a page without isolation headers
  // doesn't have; there the worker spins on the clock, as decision 0170 says.
  if (sleeper) {
    try {
      Atomics.wait(sleeper, 0, 0, ms);
      return;
    } catch {
      // A thread that may not block (a page's main thread) spins too.
    }
  }
  const end = performance.now() + ms;
  while (performance.now() < end) {
    // Spin.
  }
}

export async function runWasi(
  module: WebAssembly.Module,
  stdin: Uint8Array,
  options: WasiOptions = {},
): Promise<WasiResult> {
  const args = (options.args ?? []).map((a) => new TextEncoder().encode(`${a}\0`));
  const max = options.maxOutput ?? Infinity;
  const box: { memory?: WebAssembly.Memory } = {};
  const out: Uint8Array[] = [];
  const err: Uint8Array[] = [];
  let written = 0;
  let stdinAt = 0;
  let exit = 0;
  let cut = false;
  let trap: string | undefined;
  const stop = { exited: true };

  const mem = () => ({ view: new DataView(box.memory!.buffer), bytes: new Uint8Array(box.memory!.buffer) });
  const iovList = (iovs: number, count: number): Array<[number, number]> => {
    const v = mem().view;
    return Array.from({ length: count }, (_, i) => [v.getUint32(iovs + i * 8, true), v.getUint32(iovs + i * 8 + 4, true)]);
  };
  const nanos = (id: number) =>
    BigInt(Math.round((id === 0 ? Date.now() : performance.now()) * 1e6));

  const stdio: Calls = {
    fd_read(fd: number, iovs: number, count: number, nreadPtr: number) {
      if (fd !== 0) return E.BADF;
      let n = 0;
      for (const [ptr, len] of iovList(iovs, count)) {
        const take = Math.min(len, stdin.length - stdinAt);
        mem().bytes.set(stdin.subarray(stdinAt, stdinAt + take), ptr);
        stdinAt += take;
        n += take;
        if (take < len) break;
      }
      mem().view.setUint32(nreadPtr, n, true);
      return 0;
    },
    fd_write(fd: number, iovs: number, count: number, nwrittenPtr: number) {
      if (fd !== 1 && fd !== 2) return E.BADF;
      let n = 0;
      for (const [ptr, len] of iovList(iovs, count)) {
        const room = Math.max(0, max - written);
        const piece = mem().bytes.slice(ptr, ptr + Math.min(len, room));
        written += piece.length;
        (fd === 1 ? out : err).push(piece);
        options.onWrite?.(fd, piece);
        n += len;
        if (piece.length < len) {
          cut = true;
          throw stop;
        }
      }
      mem().view.setUint32(nwrittenPtr, n, true);
      return 0;
    },
    // Zeroed: file type unknown, no flags and no rights, which standard
    // output and input accept.
    fd_fdstat_get(_fd: number, statPtr: number) {
      mem().bytes.fill(0, statPtr, statPtr + 24);
      return 0;
    },
  };

  const folder = new MemFolder(options.files ?? {});
  const impls: Calls = {
    ...stdio,
    ...(options.files ? fsCalls(folder, mem, stdio) : { fd_prestat_get: () => E.BADF, fd_close: () => 0 }),
    environ_sizes_get(countPtr: number, sizePtr: number) {
      mem().view.setUint32(countPtr, 0, true);
      mem().view.setUint32(sizePtr, 0, true);
      return 0;
    },
    environ_get: () => 0,
    args_sizes_get(countPtr: number, sizePtr: number) {
      mem().view.setUint32(countPtr, args.length, true);
      mem().view.setUint32(sizePtr, args.reduce((n, a) => n + a.length, 0), true);
      return 0;
    },
    args_get(argvPtr: number, bufPtr: number) {
      let at = bufPtr;
      args.forEach((a, i) => {
        mem().view.setUint32(argvPtr + i * 4, at, true);
        mem().bytes.set(a, at);
        at += a.length;
      });
      return 0;
    },
    random_get(ptr: number, len: number) {
      crypto.getRandomValues(mem().bytes.subarray(ptr, ptr + len));
      return 0;
    },
    clock_res_get(_id: number, resPtr: number) {
      mem().view.setBigUint64(resPtr, BigInt(1000), true);
      return 0;
    },
    clock_time_get(id: number, _precision: bigint, timePtr: number) {
      mem().view.setBigUint64(timePtr, nanos(id), true);
      return 0;
    },
    // Waiting: only clock subscriptions, which is what `sleep` becomes.
    // Each one wakes at once after the shortest wait has passed.
    poll_oneoff(inPtr: number, outPtr: number, count: number, neventsPtr: number) {
      const { view } = mem();
      let wait = Infinity;
      for (let i = 0; i < count; i++) {
        const s = inPtr + i * 48;
        if (view.getUint8(s + 8) !== 0) return E.NOSYS;
        const timeout = Number(view.getBigUint64(s + 24, true)) / 1e6;
        const absolute = (view.getUint16(s + 40, true) & 1) !== 0;
        const id = view.getUint32(s + 16, true);
        wait = Math.min(wait, absolute ? timeout - Number(nanos(id)) / 1e6 : timeout);
      }
      waitBlocking(wait);
      const v = mem().view;
      for (let i = 0; i < count; i++) {
        const ev = outPtr + i * 32;
        mem().bytes.fill(0, ev, ev + 32);
        v.setBigUint64(ev, v.getBigUint64(inPtr + i * 48, true), true);
      }
      v.setUint32(neventsPtr, count, true);
      return 0;
    },
    sched_yield: () => 0,
    proc_exit(code: number) {
      exit = code;
      throw stop;
    },
  };

  // The import object is built from what the module asks for, so a new
  // compiler version that imports one more call still instantiates.
  const imports: Record<string, Record<string, unknown>> = {};
  for (const im of WebAssembly.Module.imports(module)) {
    if (im.kind !== "function") continue;
    (imports[im.module] ??= {})[im.name] = impls[im.name] ?? (() => E.NOSYS);
  }
  const instance = await WebAssembly.instantiate(module, imports as WebAssembly.Imports);
  box.memory = instance.exports.memory as WebAssembly.Memory;
  try {
    (instance.exports._start as () => void)();
  } catch (e) {
    // What was written before a crash stays: a panic's message comes before its trap.
    if (e !== stop) trap = e instanceof RangeError ? "stack overflow: it recurses deeper than a browser allows" : e instanceof Error ? e.message : String(e);
  }
  const text = (parts: Uint8Array[]) => new TextDecoder().decode(concat(parts));
  return { stdout: text(out), stderr: text(err), exit, cut, ...(trap ? { trap } : {}) };
}

function concat(parts: Uint8Array[]): Uint8Array {
  const all = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let at = 0;
  for (const p of parts) {
    all.set(p, at);
    at += p.length;
  }
  return all;
}
