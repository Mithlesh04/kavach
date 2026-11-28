// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

// The messages the extension sends besides opening, changing and closing
// a file, and how it reads the server's diagnostics. Plain Node, nothing
// from VS Code, so tests/client.test.js sends exactly what the extension
// sends.

'use strict';

/** `textDocument/didSave`: the server checks the whole program again. */
function saved(uri) {
  return ['textDocument/didSave', { textDocument: { uri } }];
}

/** `textDocument/codeAction` for `range`, with the diagnostics shown there. */
function codeActions(uri, range, diagnostics) {
  return [
    'textDocument/codeAction',
    { textDocument: { uri }, range, context: { diagnostics } },
  ];
}

/** `textDocument/semanticTokens/full`: the colors of every name. */
function semanticTokens(uri) {
  return ['textDocument/semanticTokens/full', { textDocument: { uri } }];
}

/**
 * A diagnostic's severity as VS Code numbers it: LSP counts error,
 * warning, information and hint from 1, VS Code from 0. A missing one is
 * an error, as LSP says.
 */
function severity(lsp) {
  return [1, 2, 3, 4].includes(lsp) ? lsp - 1 : 0;
}

/**
 * The edits of a code action's `edit`, as `[uri, edits]` pairs: from
 * `changes`, or from `documentChanges`.
 */
function edits(edit) {
  if (!edit) return [];
  if (edit.changes) return Object.entries(edit.changes);
  return (edit.documentChanges || [])
    .filter((c) => c.textDocument && c.edits)
    .map((c) => [c.textDocument.uri, c.edits]);
}

module.exports = { saved, codeActions, semanticTokens, severity, edits };
