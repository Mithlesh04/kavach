// Builds the playground engine (decisions 0078, 0170) for the browser and puts
// it where the site serves it: public/playground/engine.wasm. The folder
// is git-ignored: like every build output, the engine is built from
// source, never committed.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

const root = path.join(process.cwd(), "..");
try {
  execFileSync(
    "cargo",
    ["build", "-p", "kavach-playground", "--release", "--target", "wasm32-wasip1"],
    { cwd: root, stdio: "inherit" },
  );
} catch {
  console.error(
    "building the playground engine failed — is the target installed?\n" +
      "  rustup target add wasm32-wasip1",
  );
  process.exit(1);
}

// Cargo's build folder: CARGO_TARGET_DIR when set, as on a machine whose worktrees share one.
const target = process.env.CARGO_TARGET_DIR ? path.resolve(root, process.env.CARGO_TARGET_DIR) : path.join(root, "target");
const from = path.join(target, "wasm32-wasip1", "release", "kavach-playground.wasm");
const to = path.join(process.cwd(), "public", "playground", "engine.wasm");
fs.mkdirSync(path.dirname(to), { recursive: true });
fs.copyFileSync(from, to);
// Brotli at its best, so the engine that runs programs stays within
// decision 0170's 4 MB as sent; the page falls back to engine.wasm, which
// the host gzips, where a browser can't unpack brotli itself.
const packed = zlib.brotliCompressSync(fs.readFileSync(to), {
  params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 11, [zlib.constants.BROTLI_PARAM_SIZE_HINT]: fs.statSync(to).size },
});
fs.writeFileSync(`${to}.br`, packed);

// The editor colors code in the browser with the repository's own grammars,
// the same files the VS Code extension and the build-time highlighter use:
// Kavach, the one it includes for words that are keywords only in one place,
// and the one injected into it for text in tagged literals.
for (const g of ["kavach.tmLanguage.json", "kavach-contextual.tmLanguage.json", "kavach-embedded.tmLanguage.json"]) {
  fs.copyFileSync(path.join(root, "editors", "vscode", "syntaxes", g), path.join(process.cwd(), "public", "playground", g));
}
const mb = (n) => (n / 1024 / 1024).toFixed(2);
console.log(`playground engine: ${mb(fs.statSync(to).size)} MB, ${mb(packed.length)} MB as brotli, + grammars -> public/playground/`);
