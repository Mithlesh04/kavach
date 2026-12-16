// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

// Drives the real `kavach lsp` through client/, as the extension does:
// an error comes back as a diagnostic with its code, and hover, go to
// definition, references, completion, quick fixes and colors answer; saving a file
// checks the whole program again. Plain Node, no packages:
//
//   node editors/vscode/tests/client.test.js target/debug/kavach
//
// The project it saves to is made in the system's temporary folder and
// removed after.

'use strict';

const assert = require('assert');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { pathToFileURL } = require('url');
const { Connection } = require('../client/rpc');
const protocol = require('../client/protocol');

const KAVACH = process.argv[2] || 'kavach';

const TEXT = `fn double(n: Int) -> Int {
    n * 2
}

fn main() {
    const x: Int = "text"
    print(double(4))
}
`;

async function main() {
  const c = new Connection(KAVACH);
  const published = new Promise((resolve) => c.on('textDocument/publishDiagnostics', resolve));
  const init = await c.request('initialize', { processId: process.pid, rootUri: null, capabilities: {} });
  assert.ok(init.capabilities.hoverProvider, 'hover');
  assert.ok(init.capabilities.definitionProvider, 'go to definition');
  c.notify('initialized', {});
  const uri = pathToFileURL(path.join(os.tmpdir(), 'kavach-client-test.kav')).href;
  c.notify('textDocument/didOpen', {
    textDocument: { uri, languageId: 'kavach', version: 1, text: TEXT },
  });
  const diagnostics = await published;
  assert.strictEqual(diagnostics.uri, uri);
  // The error, and the warning that `x` is never used.
  const errors = diagnostics.diagnostics.filter((d) => d.severity === 1);
  assert.strictEqual(errors.length, 1, JSON.stringify(diagnostics));
  assert.strictEqual(errors[0].range.start.line, 5);
  assert.strictEqual(errors[0].code, 'type-mismatch', JSON.stringify(diagnostics));
  // `double` in `print(double(4))`: the call is an `Int`, and `double`
  // is declared on the first line.
  const at = { textDocument: { uri }, position: { line: 6, character: 11 } };
  const hover = await c.request('textDocument/hover', at);
  assert.ok(JSON.stringify(hover.contents).includes('Int'), JSON.stringify(hover));
  const found = await c.request('textDocument/definition', at);
  const place = Array.isArray(found) ? found[0] : found;
  assert.strictEqual(place.range.start.line, 0, JSON.stringify(found));
  // Its declaration and its one use.
  const uses = await c.request('textDocument/references', { ...at, context: { includeDeclaration: true } });
  assert.deepStrictEqual(uses.map((u) => u.range.start.line), [0, 6], JSON.stringify(uses));
  // After `dou` in `print(dou)`, once typed.
  c.notify('textDocument/didChange', {
    textDocument: { uri, version: 2 },
    contentChanges: [{ text: TEXT.replace('print(double(4))', 'print(dou)') }],
  });
  const done = await c.request('textDocument/completion', {
    textDocument: { uri },
    position: { line: 6, character: 13 },
  });
  // Every name with those letters in order; `double` among them.
  assert.ok(done.items.some((i) => i.label === 'double'), JSON.stringify(done));
  await c.stop();
}

/** Every `publishDiagnostics` of a connection, and a wait for the next of a file. */
function diagnosticsOf(c) {
  const seen = [];
  let waiting = [];
  c.on('textDocument/publishDiagnostics', (params) => {
    seen.push(params);
    const ready = waiting.filter((w) => w.uri === params.uri);
    waiting = waiting.filter((w) => w.uri !== params.uri);
    ready.forEach((w) => w.resolve(params.diagnostics));
  });
  const next = (uri) => new Promise((resolve) => waiting.push({ uri, resolve }));
  return { seen, next };
}

const GPU = `fn helper(x: Float32) -> Float32 {
    x * 2.0
}

gpu fn run(x: Float32) -> Float32 {
    helper(x)
}

fn main() {}
`;

/** A quick fix and the colors, asked for as the extension asks. */
async function fixesAndColors() {
  const c = new Connection(KAVACH);
  const { next } = diagnosticsOf(c);
  await c.request('initialize', { processId: process.pid, rootUri: null, capabilities: {} });
  const uri = pathToFileURL(path.join(os.tmpdir(), 'kavach-client-gpu.kav')).href;
  const shown = next(uri);
  c.notify('textDocument/didOpen', { textDocument: { uri, languageId: 'kavach', version: 1, text: GPU } });
  const found = await shown;
  const gpu = found.filter((d) => d.code === 'gpu');
  assert.strictEqual(gpu.length, 1, JSON.stringify(found));
  const actions = await c.request(...protocol.codeActions(uri, gpu[0].range, gpu));
  assert.strictEqual(actions[0].title, 'Mark `helper` as a `gpu fn`', JSON.stringify(actions));
  const edits = protocol.edits(actions[0].edit);
  assert.deepStrictEqual(edits.map(([u, e]) => [u, e[0].newText]), [[uri, 'gpu ']]);
  const colors = await c.request(...protocol.semanticTokens(uri));
  assert.ok(colors.data.length > 0 && colors.data.length % 5 === 0, JSON.stringify(colors));
  await c.stop();
}

/**
 * A change inside a body is checked in its file alone (13.12); saving it
 * checks the whole program, so the other file learns its `pub fn` is no
 * longer used. The project's files are in `source`, as `layout` says.
 */
async function savingChecksTheWholeProgram(source, layout) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'kavach-client-'));
  try {
    const src = path.join(root, source);
    fs.mkdirSync(src);
    const toml = '[package]\nname = "saving"\nversion = "0.1.0"\nedition = "2026"\n' + layout;
    fs.writeFileSync(path.join(root, 'kavach.toml'), toml);
    const main = 'use money\n\nfn main() {\n    print(money.total())\n}\n';
    const money = 'pub fn total() -> Int {\n    3\n}\n';
    fs.writeFileSync(path.join(src, 'main.kav'), main);
    fs.writeFileSync(path.join(src, 'money.kav'), money);
    const mainUri = pathToFileURL(path.join(src, 'main.kav')).href;
    const moneyUri = pathToFileURL(path.join(src, 'money.kav')).href;
    let log = '';
    const c = new Connection(KAVACH, (text) => { log += text; });
    const { seen, next } = diagnosticsOf(c);
    await c.request('initialize', { processId: process.pid, rootUri: null, capabilities: {} });
    const open = (uri, text) => c.notify('textDocument/didOpen', {
      textDocument: { uri, languageId: 'kavach', version: 1, text },
    });
    let shown = next(moneyUri);
    open(mainUri, main);
    open(moneyUri, money);
    assert.deepStrictEqual(await shown, [], 'nothing wrong at first');
    // `print(1)`: `total` is now unused, but only main.kav is checked.
    const changed = main.replace('money.total()', '1');
    shown = next(mainUri);
    c.notify('textDocument/didChange', {
      textDocument: { uri: mainUri, version: 2 },
      contentChanges: [{ text: changed }],
    });
    await shown;
    const unused = (list) => list.some((d) => d.code === 'unused' && d.message.includes('`total`'));
    const before = seen.filter((p) => p.uri === moneyUri).map((p) => p.diagnostics);
    assert.ok(!before.some(unused), 'money.kav is not checked again before the save');
    fs.writeFileSync(path.join(src, 'main.kav'), changed);
    shown = next(moneyUri);
    c.notify(...protocol.saved(mainUri));
    const after = await shown;
    assert.ok(unused(after), JSON.stringify(after));
    assert.strictEqual(after[0].severity, 2, 'a warning');
    assert.strictEqual(protocol.severity(after[0].severity), 1, 'shown as a warning in VS Code');
    await c.stop();
    assert.ok(!log.includes('panicked'), log);
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
}

async function all() {
  assert.deepStrictEqual([1, 2, 3, 4, undefined].map(protocol.severity), [0, 1, 2, 3, 0]);
  await main();
  await fixesAndColors();
  await savingChecksTheWholeProgram('src', '');
  // A project with a layout of its own (10.3).
  await savingChecksTheWholeProgram('the app', '\n[layout]\nsource = "the app"\n');
  console.log('client test: ok');
}

setTimeout(() => {
  console.error('client test: no answer within 60 seconds');
  process.exit(1);
}, 60000).unref();

all().catch((e) => {
  console.error(e);
  process.exit(1);
});
