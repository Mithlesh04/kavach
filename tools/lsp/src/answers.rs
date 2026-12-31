// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The requests about an open, saved document that read its compile:
//! hover, definition, references, links, "N uses", the call hierarchy
//! and rename; and completion, which compiles versions of its text.

use crate::navigate::Place;
use crate::{Document, Server, calls, complete, diagnostics, hover, navigate, rename, uri};
use serde_json::{Value, json};

impl Server {
    /// The answer to request `method`, or `None` when it isn't one of
    /// these.
    pub(crate) fn answer(
        &self,
        method: &str,
        params: &Value,
    ) -> Option<Result<Value, (i64, String)>> {
        // The call hierarchy's items say which document found them.
        let uri = match method {
            "callHierarchy/incomingCalls" | "callHierarchy/outgoingCalls" => {
                params["item"]["data"]["doc"].as_str()
            }
            _ => params["textDocument"]["uri"].as_str(),
        }
        .unwrap_or("");
        let saved = self
            .docs
            .get(uri)
            .and_then(|d| Some((d, d.path.as_deref()?)));
        let empty = match method {
            "textDocument/hover" | "textDocument/definition" | "textDocument/completion" => {
                Value::Null
            }
            "textDocument/prepareCallHierarchy" | "textDocument/prepareRename" => Value::Null,
            "textDocument/references"
            | "textDocument/documentLink"
            | "textDocument/codeLens"
            | "callHierarchy/incomingCalls"
            | "callHierarchy/outgoingCalls" => json!([]),
            "textDocument/rename" => json!({"changes": {}}),
            _ => return None,
        };
        let Some((doc, path)) = saved else {
            return Some(Ok(empty));
        };
        if method == "textDocument/completion" {
            return Some(Ok(self.complete(doc, path, params)));
        }
        let checked = self.checked(path, &doc.text);
        let (c, text, at) = (&checked.0, doc.text.as_str(), &params["position"]);
        let uri_of = |file: &str| self.uri_of(file, path, uri);
        let located = |places: Vec<Place>| -> Vec<Value> {
            (places.into_iter())
                .map(|(file, range)| json!({"uri": uri_of(&file), "range": range}))
                .collect()
        };
        Some(Ok(match method {
            "textDocument/hover" => hover::hover(c, path, text, at),
            "textDocument/definition" => {
                let mut found = located(navigate::definition(c, path, text, at));
                match found.len() {
                    0 => Value::Null,
                    1 => found.remove(0),
                    _ => json!(found),
                }
            }
            "textDocument/references" => {
                let declaration = params["context"]["includeDeclaration"].as_bool();
                json!(located(navigate::references(
                    c,
                    path,
                    text,
                    at,
                    declaration.unwrap_or(true)
                )))
            }
            "textDocument/documentLink" => json!(navigate::links(c, path)),
            "textDocument/codeLens" => json!(navigate::lenses(c, path)),
            "textDocument/prepareCallHierarchy" => calls::prepare(c, path, text, at, uri, &uri_of),
            "callHierarchy/incomingCalls" => calls::calls(c, &params["item"], false, &uri_of),
            "callHierarchy/outgoingCalls" => calls::calls(c, &params["item"], true, &uri_of),
            "textDocument/prepareRename" => rename::prepare(c, path, text, at),
            _ => {
                let new = params["newName"].as_str().unwrap_or("");
                let places = match rename::rename(c, path, text, at, new) {
                    Ok(places) => places,
                    Err(why) => return Some(Err((-32803, why))),
                };
                let mut changes = serde_json::Map::new();
                for ((file, range), text) in places {
                    let edits = changes.entry(uri_of(&file)).or_insert_with(|| json!([]));
                    if let Some(list) = edits.as_array_mut() {
                        list.push(json!({"range": range, "newText": text}));
                    }
                }
                json!({"changes": changes})
            }
        }))
    }

    /// The URI of `file`: the editor's own for an open document (`path`
    /// is the one at `uri`), else made from the path.
    fn uri_of(&self, file: &str, path: &str, uri: &str) -> String {
        match self.open(file) {
            _ if file == path => uri.to_string(),
            Some((u, _)) => u.clone(),
            None => uri::from_path(file),
        }
    }

    /// Code completion in document `doc`, saved at `path`.
    fn complete(&self, doc: &Document, path: &str, params: &Value) -> Value {
        let check = |text: &str| {
            diagnostics::check(
                path,
                text,
                |p| self.open(p).map(|(_, d)| d.text.clone()),
                None,
            )
            .0
        };
        complete::complete(path, &doc.text, &params["position"], check)
    }
}
