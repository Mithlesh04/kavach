"use client";

// The compiler for the browser (decision 0078), fetched once, when a page
// first needs it: the playground, and the challenge on the home page.

const base = () => process.env.NEXT_PUBLIC_BASE_PATH ?? "";

function canUnbrotli(): boolean {
  try {
    new DecompressionStream("brotli" as CompressionFormat);
    return true;
  } catch {
    return false;
  }
}

let enginePromise: Promise<WebAssembly.Module> | null = null;
export function engine(): Promise<WebAssembly.Module> {
  enginePromise ??= (async () => {
    // The brotli copy is a third of what the host sends for engine.wasm;
    // a browser that can't unpack brotli itself takes engine.wasm.
    if (canUnbrotli()) {
      const res = await fetch(`${base()}/playground/engine.wasm.br`);
      if (res.ok && res.body) {
        return WebAssembly.compile(await new Response(res.body.pipeThrough(new DecompressionStream("brotli" as CompressionFormat))).arrayBuffer());
      }
    }
    const res = await fetch(`${base()}/playground/engine.wasm`);
    if (!res.ok) throw new Error(`status ${res.status}`);
    return WebAssembly.compile(await res.arrayBuffer());
  })();
  return enginePromise;
}
