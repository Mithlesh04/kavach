# editors/vscode/client

The extension's side of the Language Server Protocol, in plain Node with no npm packages, so the extension installs as it is.

| File | Job |
|---|---|
| `rpc.js` | Starts `kavach lsp` and exchanges JSON-RPC messages with it over standard input and output, framed with `Content-Length` headers |
| `protocol.js` | The other messages the extension sends (a file saved, quick fixes, colors) and how it reads a diagnostic's severity and a fix's edits, so the client test sends the same ones |
