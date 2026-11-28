// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

// The VS Code side of the Kavach language server (`kavach lsp`, spec 10.5
// and 13.12): errors as you type, hover, go to definition, completion,
// quick fixes and colors for `.kav` files. The messages go through
// `client/rpc.js`, and the ones a test also sends are built in
// `client/protocol.js`; nothing else is needed, so the extension installs
// without any npm packages.

'use strict';

const vscode = require('vscode');
const { Connection } = require('./client/rpc');
const protocol = require('./client/protocol');

let connection;
let output;
let diagnostics;
/** Whether the server already started again by itself once. */
let restarted = false;

/** An LSP range as a VS Code `Range`, and back. */
function range(r) {
  return new vscode.Range(r.start.line, r.start.character, r.end.line, r.end.character);
}
function lspRange(r) {
  return {
    start: { line: r.start.line, character: r.start.character },
    end: { line: r.end.line, character: r.end.character },
  };
}

function position(document, at) {
  return {
    textDocument: { uri: document.uri.toString() },
    position: { line: at.line, character: at.character },
  };
}

const isKavach = (document) => document.languageId === 'kavach';

/** A diagnostic from the server as VS Code shows it, with its code (13.6). */
function diagnostic(d) {
  const shown = new vscode.Diagnostic(range(d.range), d.message, protocol.severity(d.severity));
  shown.source = 'kavach';
  if (d.code !== undefined) shown.code = d.code;
  return shown;
}

/** A VS Code diagnostic as the server sent it, for a code action request. */
function lspDiagnostic(d) {
  const code = typeof d.code === 'object' && d.code ? d.code.value : d.code;
  return { range: lspRange(d.range), message: d.message, severity: d.severity + 1, code, source: d.source };
}

function opened(document) {
  if (!isKavach(document)) return;
  connection.notify('textDocument/didOpen', {
    textDocument: {
      uri: document.uri.toString(),
      languageId: 'kavach',
      version: document.version,
      text: document.getText(),
    },
  });
}

/** Starts the server, and tells it which files are open. Returns its capabilities. */
async function start() {
  const command = vscode.workspace.getConfiguration('kavach').get('path') || 'kavach';
  const started = new Connection(command, (text) => output.append(text));
  connection = started;
  started.process.on('error', (e) => {
    vscode.window.showWarningMessage(
      `Kavach: can't start \`${command} lsp\` (${e.message}). Set "kavach.path" to the kavach program.`,
    );
  });
  started.process.on('exit', (code) => {
    if (started.stopping || connection !== started) return;
    output.appendLine(`kavach lsp stopped (exit code ${code}).`);
    if (!restarted) {
      restarted = true;
      start().catch((e) => output.appendLine(`kavach lsp didn't start again: ${e.message}`));
      return;
    }
    vscode.window.showWarningMessage(
      'Kavach: the language server stopped. Run "Kavach: Restart language server" to start it again.',
    );
  });
  started.on('textDocument/publishDiagnostics', (params) => {
    diagnostics.set(vscode.Uri.parse(params.uri), params.diagnostics.map(diagnostic));
  });
  const init = await started.request('initialize', {
    processId: process.pid,
    rootUri: null,
    capabilities: {},
  });
  started.notify('initialized', {});
  vscode.workspace.textDocuments.forEach(opened);
  return init.capabilities;
}

async function restart() {
  if (connection) {
    const old = connection;
    connection = undefined;
    await old.stop();
  }
  diagnostics.clear();
  restarted = false;
  await start();
}

async function activate(context) {
  output = vscode.window.createOutputChannel('Kavach');
  diagnostics = vscode.languages.createDiagnosticCollection('kavach');
  context.subscriptions.push(output, diagnostics);
  const capabilities = await start();
  const legend = capabilities.semanticTokensProvider.legend;
  context.subscriptions.push(
    vscode.commands.registerCommand('kavach.restartServer', restart),
    vscode.workspace.onDidOpenTextDocument(opened),
    // The whole text each time: simple, and checks are fast.
    vscode.workspace.onDidChangeTextDocument((e) => {
      if (!isKavach(e.document)) return;
      connection.notify('textDocument/didChange', {
        textDocument: { uri: e.document.uri.toString(), version: e.document.version },
        contentChanges: [{ text: e.document.getText() }],
      });
    }),
    // A save checks the whole program again (13.12).
    vscode.workspace.onDidSaveTextDocument((document) => {
      if (isKavach(document)) connection.notify(...protocol.saved(document.uri.toString()));
    }),
    vscode.workspace.onDidCloseTextDocument((document) => {
      if (!isKavach(document)) return;
      connection.notify('textDocument/didClose', {
        textDocument: { uri: document.uri.toString() },
      });
    }),
    vscode.languages.registerHoverProvider('kavach', {
      async provideHover(document, at) {
        const hover = await connection.request('textDocument/hover', position(document, at));
        if (!hover || !hover.contents) return null;
        const text = typeof hover.contents === 'string' ? hover.contents : hover.contents.value;
        return new vscode.Hover(new vscode.MarkdownString(text));
      },
    }),
    vscode.languages.registerCompletionItemProvider('kavach', {
      async provideCompletionItems(document, at) {
        const found = await connection.request('textDocument/completion', position(document, at));
        if (!found) return [];
        // LSP numbers the kinds from 1, VS Code from 0.
        return found.items.map((i) => new vscode.CompletionItem(i.label, i.kind - 1));
      },
    }, '.'),
    vscode.languages.registerDefinitionProvider('kavach', {
      async provideDefinition(document, at) {
        const found = await connection.request('textDocument/definition', position(document, at));
        if (!found) return null;
        const places = Array.isArray(found) ? found : [found];
        return places.map((p) => new vscode.Location(vscode.Uri.parse(p.uri), range(p.range)));
      },
    }),
    vscode.languages.registerCodeActionsProvider('kavach', {
      async provideCodeActions(document, at, context) {
        const shown = context.diagnostics.filter((d) => d.source === 'kavach').map(lspDiagnostic);
        const [method, params] = protocol.codeActions(document.uri.toString(), lspRange(at), shown);
        const found = await connection.request(method, params);
        return (found || []).map((a) => {
          const action = new vscode.CodeAction(a.title, vscode.CodeActionKind.QuickFix);
          action.isPreferred = Boolean(a.isPreferred);
          action.edit = new vscode.WorkspaceEdit();
          for (const [uri, edits] of protocol.edits(a.edit)) {
            for (const e of edits) action.edit.replace(vscode.Uri.parse(uri), range(e.range), e.newText);
          }
          return action;
        });
      },
    }, { providedCodeActionKinds: [vscode.CodeActionKind.QuickFix] }),
    vscode.languages.registerDocumentSemanticTokensProvider('kavach', {
      async provideDocumentSemanticTokens(document) {
        const found = await connection.request(...protocol.semanticTokens(document.uri.toString()));
        return new vscode.SemanticTokens(new Uint32Array((found && found.data) || []));
      },
    }, new vscode.SemanticTokensLegend(legend.tokenTypes, legend.tokenModifiers)),
  );
}

function deactivate() {
  return connection ? connection.stop() : undefined;
}

module.exports = { activate, deactivate };
