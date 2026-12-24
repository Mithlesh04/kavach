// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

// Debugging a Kavach program (spec 10.5): the `kavach` debug type builds
// the program with `kavach build --debug`, not optimized, whose symbol
// file holds its lines and variables, then
// starts a native debugger on it, one VS Code already has: the C/C++
// extension (`cppvsdbg` on Windows, `cppdbg` with gdb elsewhere) or
// CodeLLDB (`lldb`). Kavach brings no debugger of its own.
//
// Nothing here loads `vscode` itself: `register` is given it, so
// `tests/debug.test.js` checks the rest in plain Node.

'use strict';

const fs = require('fs');
const path = require('path');

const CPPTOOLS = 'ms-vscode.cpptools';
const CODELLDB = 'vadimcn.vscode-lldb';

/** The configuration a new launch.json starts with. */
const INITIAL = {
  type: 'kavach',
  request: 'launch',
  name: 'Debug Kavach program',
  program: '${file}',
};

/**
 * Where the program for `file` is built: `.kavach/debug/` in `folder`
 * (the workspace folder, or the file's own), named after the file.
 */
function builtPath(file, folder, platform) {
  const name = path.basename(file, '.kav') + (platform === 'win32' ? '.exe' : '');
  return path.join(folder || path.dirname(file), '.kavach', 'debug', name);
}

/**
 * The native debugger's configuration for the built program `exe`, or
 * null when no debugger it can use is installed. `installed(id)` says
 * whether an extension is there.
 */
function nativeConfig(platform, installed, name, exe, args, cwd) {
  const launch = { request: 'launch', name, program: exe, args, cwd };
  const cpptools = installed(CPPTOOLS);
  const codelldb = installed(CODELLDB);
  if (cpptools && platform === 'win32') {
    return { ...launch, type: 'cppvsdbg', console: 'integratedTerminal' };
  }
  // macOS has no gdb; CodeLLDB is the usual debugger there.
  if (codelldb && (platform === 'darwin' || !cpptools)) {
    return { ...launch, type: 'lldb' };
  }
  if (cpptools) {
    const mode = platform === 'darwin' ? 'lldb' : 'gdb';
    return { ...launch, type: 'cppdbg', MIMode: mode, externalConsole: false };
  }
  return null;
}

/** What a `kavach` older than 1.1, which has no `build --debug`, answers. */
const TOO_OLD = "doesn't take these arguments";

/**
 * Runs `kavach build --debug`, its output in `panel`; resolves to
 * `built`, `failed`, or `old` when this `kavach` can't build for a debugger.
 */
function build(spawn, command, file, exe, panel) {
  const args = ['build', '--debug', file, '-o', exe];
  panel.clear();
  panel.appendLine(`$ kavach ${args.join(' ')}`);
  return new Promise((resolve) => {
    const child = spawn(command, args, { cwd: path.dirname(file) });
    let errors = '';
    child.stdout.on('data', (b) => panel.append(b.toString()));
    child.stderr.on('data', (b) => {
      errors += b.toString();
      panel.append(b.toString());
    });
    child.on('error', (e) => {
      panel.appendLine(`can't start \`${command}\`: ${e.message}`);
      resolve('failed');
    });
    child.on('close', (code) => {
      resolve(code === 0 ? 'built' : errors.includes(TOO_OLD) ? 'old' : 'failed');
    });
  });
}

/** Registers the `kavach` debug type. */
function register(vscode, context, panel, spawn) {
  const provider = {
    provideDebugConfigurations: () => [INITIAL],
    // F5 with no launch.json: debug the open `.kav` file.
    resolveDebugConfiguration(folder, config) {
      if (!config.type && !config.request && !config.name) {
        const editor = vscode.window.activeTextEditor;
        if (!editor || editor.document.languageId !== 'kavach') return undefined;
        return { ...INITIAL };
      }
      return config;
    },
    async resolveDebugConfigurationWithSubstitutedVariables(folder, config) {
      const file = config.program;
      if (!file || !file.endsWith('.kav')) {
        vscode.window.showErrorMessage('Kavach: "program" must be a .kav file.');
        return undefined;
      }
      const installed = (id) => vscode.extensions.getExtension(id) !== undefined;
      const exe = builtPath(file, folder && folder.uri.fsPath, process.platform);
      const cwd = config.cwd || (folder ? folder.uri.fsPath : path.dirname(file));
      const native = nativeConfig(process.platform, installed, config.name, exe, config.args || [], cwd);
      if (!native) {
        const wanted = process.platform === 'darwin' ? 'CodeLLDB' : 'C/C++ (ms-vscode.cpptools) or CodeLLDB';
        vscode.window.showErrorMessage(`Kavach: debugging needs the ${wanted} extension.`);
        return undefined;
      }
      for (const d of vscode.workspace.textDocuments) {
        if (d.isDirty && d.languageId === 'kavach') await d.save();
      }
      fs.mkdirSync(path.dirname(exe), { recursive: true });
      const command = vscode.workspace.getConfiguration('kavach').get('path') || 'kavach';
      const how = await build(spawn, command, file, exe, panel);
      if (how === 'old') {
        vscode.window.showErrorMessage(
          `Kavach: debugging needs Kavach 1.1 or later, and \`${command}\` is older. Update it, or set "kavach.path" to a newer one.`,
        );
        return undefined;
      }
      if (how !== 'built') {
        panel.show(true);
        vscode.window.showErrorMessage("Kavach: the program didn't build; see the Kavach: Run panel.");
        return undefined;
      }
      await vscode.debug.startDebugging(folder, native);
      // Undefined ends this session quietly: the native one runs instead.
      return undefined;
    },
  };
  context.subscriptions.push(vscode.debug.registerDebugConfigurationProvider('kavach', provider));
}

module.exports = { INITIAL, builtPath, nativeConfig, build, register };
