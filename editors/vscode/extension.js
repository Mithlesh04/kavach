// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

// The VS Code side of the Kavach language server (`kavach lsp`, spec 10.5
// and 13.12): errors as you type, hover, go to definition, completion,
// quick fixes, colors, references, "N uses" above declarations, "▶ Run"
// above `fn main`, each `example` and `test` (spec 10.9), links on embedded
// paths, the call hierarchy and rename for `.kav` files, and debugging
// (`debug.js`). The messages go through
// `client/rpc.js`, and the ones a test also sends are built in
// `client/protocol.js`; nothing else is needed, so the extension installs
// without any npm packages.

'use strict';

const vscode = require('vscode');
const { spawn } = require('child_process');
const path = require('path');
const { Connection } = require('./client/rpc');
const protocol = require('./client/protocol');
const debug = require('./debug');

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

/** LSP locations as VS Code `Location`s. */
function locations(found) {
  return (found || []).map((p) => new vscode.Location(vscode.Uri.parse(p.uri), range(p.range)));
}

/** An LSP workspace edit (a fix's, a rename's) as a VS Code one. */
function workspaceEdit(lsp) {
  const edit = new vscode.WorkspaceEdit();
  for (const [uri, edits] of protocol.edits(lsp)) {
    for (const e of edits) edit.replace(vscode.Uri.parse(uri), range(e.range), e.newText);
  }
  return edit;
}

/** A call hierarchy item from the server, kept whole to send back. */
function callItem(i) {
  const uri = vscode.Uri.parse(i.uri);
  const item = new vscode.CallHierarchyItem(
    vscode.SymbolKind.Function, i.name, '', uri, range(i.range), range(i.selectionRange),
  );
  item.lsp = i;
  return item;
}

/** A completion item from the server, with its signature, docs and `use` line. */
function completionItem(i) {
  const label = i.labelDetails ? { label: i.label, description: i.labelDetails.description } : i.label;
  // LSP numbers the kinds from 1, VS Code from 0.
  const item = new vscode.CompletionItem(label, i.kind - 1);
  item.detail = i.detail;
  if (i.documentation) item.documentation = new vscode.MarkdownString(i.documentation.value);
  item.sortText = i.sortText;
  item.additionalTextEdits = (i.additionalTextEdits || [])
    .map((e) => new vscode.TextEdit(range(e.range), e.newText));
  return item;
}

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

/**
 * "▶ Run" (spec 10.9): saves the file, then runs `kavach` with the lens's
 * arguments in the file's folder, its output shown in the "Kavach: Run"
 * output panel.
 */
async function run(args, uri, panel) {
  const document = vscode.workspace.textDocuments.find((d) => d.uri.toString() === uri.toString());
  if (document && document.isDirty) await document.save();
  const command = vscode.workspace.getConfiguration('kavach').get('path') || 'kavach';
  panel.clear();
  panel.show(true);
  panel.appendLine(`$ kavach ${args.join(' ')}`);
  const child = spawn(command, args, { cwd: path.dirname(uri.fsPath) });
  child.stdout.on('data', (b) => panel.append(b.toString()));
  child.stderr.on('data', (b) => panel.append(b.toString()));
  child.on('error', (e) => panel.appendLine(`can't start \`${command}\`: ${e.message}`));
  child.on('close', (code) => panel.appendLine(`(exit code ${code})`));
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
  const runs = vscode.window.createOutputChannel('Kavach: Run');
  diagnostics = vscode.languages.createDiagnosticCollection('kavach');
  context.subscriptions.push(output, runs, diagnostics);
  // Before the server starts, so debugging works without it.
  debug.register(vscode, context, runs, spawn);
  const capabilities = await start();
  const legend = capabilities.semanticTokensProvider.legend;
  context.subscriptions.push(
    vscode.commands.registerCommand('kavach.restartServer', restart),
    vscode.commands.registerCommand('kavach.run', (args, uri) => run(args, uri, runs)),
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
        return found ? found.items.map(completionItem) : [];
      },
    }, '.'),
    vscode.languages.registerDefinitionProvider('kavach', {
      async provideDefinition(document, at) {
        const found = await connection.request('textDocument/definition', position(document, at));
        if (!found) return null;
        return locations(Array.isArray(found) ? found : [found]);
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
          action.edit = workspaceEdit(a.edit);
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
    vscode.languages.registerReferenceProvider('kavach', {
      async provideReferences(document, at, context) {
        const declaration = { includeDeclaration: context.includeDeclaration };
        const params = { ...position(document, at), context: declaration };
        return locations(await connection.request('textDocument/references', params));
      },
    }),
    vscode.languages.registerDocumentLinkProvider('kavach', {
      async provideDocumentLinks(document) {
        const params = { textDocument: { uri: document.uri.toString() } };
        const found = await connection.request('textDocument/documentLink', params);
        return (found || []).map((l) => new vscode.DocumentLink(range(l.range), vscode.Uri.parse(l.target)));
      },
    }),
    // "N uses" above each declaration; a click lists them. "▶ Run" runs
    // the `kavach` command the server gives.
    vscode.languages.registerCodeLensProvider('kavach', {
      async provideCodeLenses(document) {
        const params = { textDocument: { uri: document.uri.toString() } };
        const found = await connection.request('textDocument/codeLens', params);
        return (found || []).map((l) => {
          const at = range(l.range).start;
          const command = l.command.command === 'kavach.run'
            ? { title: l.command.title, command: 'kavach.run', arguments: [l.command.arguments[0], document.uri] }
            : { title: l.command.title, command: 'kavach.showUses', arguments: [document.uri, at] };
          return new vscode.CodeLens(range(l.range), command);
        });
      },
    }),
    vscode.commands.registerCommand('kavach.showUses', async (uri, at) => {
      const params = {
        textDocument: { uri: uri.toString() },
        position: { line: at.line, character: at.character },
        context: { includeDeclaration: false },
      };
      const found = await connection.request('textDocument/references', params);
      await vscode.commands.executeCommand('editor.action.showReferences', uri, at, locations(found));
    }),
    vscode.languages.registerRenameProvider('kavach', {
      async prepareRename(document, at) {
        const found = await connection.request('textDocument/prepareRename', position(document, at));
        if (!found) throw new Error("This name can't be renamed: it is built in, or not the program's own.");
        return { range: range(found.range), placeholder: found.placeholder };
      },
      async provideRenameEdits(document, at, newName) {
        const params = { ...position(document, at), newName };
        return workspaceEdit(await connection.request('textDocument/rename', params));
      },
    }),
    vscode.languages.registerCallHierarchyProvider('kavach', {
      async prepareCallHierarchy(document, at) {
        const found = await connection.request('textDocument/prepareCallHierarchy', position(document, at));
        return (found || []).map(callItem);
      },
      async provideCallHierarchyIncomingCalls(item) {
        const found = await connection.request('callHierarchy/incomingCalls', { item: item.lsp });
        return (found || []).map((c) => new vscode.CallHierarchyIncomingCall(callItem(c.from), c.fromRanges.map(range)));
      },
      async provideCallHierarchyOutgoingCalls(item) {
        const found = await connection.request('callHierarchy/outgoingCalls', { item: item.lsp });
        return (found || []).map((c) => new vscode.CallHierarchyOutgoingCall(callItem(c.to), c.fromRanges.map(range)));
      },
    }),
  );
}

function deactivate() {
  return connection ? connection.stop() : undefined;
}

module.exports = { activate, deactivate };
