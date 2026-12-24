// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

// Checks `debug.js` in plain Node, with stand-ins for VS Code and for
// `kavach build`: which native debugger each system gets, where the
// program is built, and that F5 builds it and then starts that debugger.
//
//   node editors/vscode/tests/debug.test.js

'use strict';

const assert = require('assert');
const { EventEmitter } = require('events');
const fs = require('fs');
const os = require('os');
const path = require('path');
const debug = require('../debug');

const CPPTOOLS = 'ms-vscode.cpptools';
const CODELLDB = 'vadimcn.vscode-lldb';
const has = (...ids) => (id) => ids.includes(id);

// Which debugger: the system's own through the C/C++ extension, CodeLLDB
// on macOS or when it is the only one, nothing when neither is there.
const table = [
  ['win32', [CPPTOOLS], 'cppvsdbg', undefined],
  ['win32', [CPPTOOLS, CODELLDB], 'cppvsdbg', undefined],
  ['win32', [CODELLDB], 'lldb', undefined],
  ['linux', [CPPTOOLS], 'cppdbg', 'gdb'],
  ['linux', [CPPTOOLS, CODELLDB], 'cppdbg', 'gdb'],
  ['linux', [CODELLDB], 'lldb', undefined],
  ['darwin', [CPPTOOLS], 'cppdbg', 'lldb'],
  ['darwin', [CPPTOOLS, CODELLDB], 'lldb', undefined],
];
for (const [platform, ids, type, mode] of table) {
  const c = debug.nativeConfig(platform, has(...ids), 'Debug', '/w/shop', ['--fast'], '/w');
  assert.strictEqual(c.type, type, `${platform} ${ids}`);
  assert.strictEqual(c.MIMode, mode, `${platform} ${ids}`);
  assert.deepStrictEqual([c.request, c.program, c.cwd], ['launch', '/w/shop', '/w']);
  assert.deepStrictEqual(c.args, ['--fast']);
}
assert.strictEqual(debug.nativeConfig('linux', has(), 'Debug', '/w/shop', [], '/w'), null);

// Built into `.kavach/debug/` of the workspace, or of the file's folder.
const shop = path.join('w', 'src', 'shop.kav');
assert.strictEqual(debug.builtPath(shop, 'w', 'linux'), path.join('w', '.kavach', 'debug', 'shop'));
assert.strictEqual(debug.builtPath(shop, undefined, 'win32'), path.join('w', 'src', '.kavach', 'debug', 'shop.exe'));

// F5: saves the Kavach files, builds with `kavach build --debug <file> -o <exe>`,
// then starts the native debugger, and ends the `kavach` session itself.
async function f5(builds, says = '') {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'kavach-debug-'));
  const file = path.join(folder, 'shop.kav');
  const calls = { spawned: [], started: [], errors: [], saved: 0 };
  const panel = { clear() {}, show() {}, append() {}, appendLine() {} };
  let provider;
  const vscode = {
    window: {
      activeTextEditor: { document: { languageId: 'kavach' } },
      showErrorMessage: (m) => calls.errors.push(m),
    },
    extensions: { getExtension: (id) => (id === CPPTOOLS ? {} : undefined) },
    workspace: {
      textDocuments: [{ isDirty: true, languageId: 'kavach', save: async () => calls.saved++ }],
      getConfiguration: () => ({ get: () => '/opt/kavach' }),
    },
    debug: {
      registerDebugConfigurationProvider: (type, p) => {
        assert.strictEqual(type, 'kavach');
        provider = p;
        return {};
      },
      startDebugging: async (f, c) => calls.started.push(c),
    },
  };
  const spawn = (command, args) => {
    calls.spawned.push([command, ...args]);
    const child = new EventEmitter();
    child.stdout = new EventEmitter();
    child.stderr = new EventEmitter();
    setImmediate(() => {
      if (says) child.stderr.emit('data', Buffer.from(says));
      child.emit('close', builds ? 0 : 1);
    });
    return child;
  };
  debug.register(vscode, { subscriptions: [] }, panel, spawn);
  const ws = { uri: { fsPath: folder } };
  // No launch.json: the open file.
  const config = provider.resolveDebugConfiguration(ws, {});
  assert.strictEqual(config.program, '${file}');
  const done = await provider.resolveDebugConfigurationWithSubstitutedVariables(ws, { ...config, program: file });
  assert.strictEqual(done, undefined);
  fs.rmSync(folder, { recursive: true, force: true });
  return { calls, file, folder };
}

(async () => {
  const { calls, file, folder } = await f5(true);
  const exe = debug.builtPath(file, folder, process.platform);
  assert.deepStrictEqual(calls.spawned, [['/opt/kavach', 'build', '--debug', file, '-o', exe]]);
  assert.strictEqual(calls.saved, 1);
  assert.strictEqual(calls.started.length, 1);
  assert.strictEqual(calls.started[0].program, exe);
  assert.deepStrictEqual(calls.errors, []);

  // A program that doesn't build starts no debugger, and says so.
  const failed = await f5(false);
  assert.strictEqual(failed.calls.started.length, 0);
  assert.match(failed.calls.errors[0], /didn't build/);

  // A `kavach` older than 1.1 has no `--debug`: the message says so.
  const old = await f5(false, "error: `kavach build` doesn't take these arguments; its usage:");
  assert.strictEqual(old.calls.started.length, 0);
  assert.strictEqual(old.calls.errors.length, 1);
  assert.match(old.calls.errors[0], /needs Kavach 1\.1 or later.*kavach\.path/);
  console.log('debug.test.js: ok');
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
