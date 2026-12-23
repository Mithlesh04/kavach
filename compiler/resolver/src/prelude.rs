// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Names that every module can use without `use` (spec 10.2, 8.1, 6.4).

/// Built-in types (spec 2.1, 2.2, 6, 9) and the interfaces the language
/// itself relies on (`Display` 1.11, `Drop` 6.1, `Comparable` 2.9,
/// `Columns` 2.26).
pub const TYPES: &[&str] = &[
    "Int",
    "Int8",
    "Int16",
    "Int32",
    "UInt8",
    "UInt16",
    "UInt32",
    "UInt64",
    "UInt",
    "Float",
    "Float32",
    "Decimal",
    "BigInt",
    "Bool",
    "Char",
    "String",
    "Bytes",
    "List",
    "Dict",
    "Set",
    "Shared",
    "Weak",
    "Frozen",
    "Ring",
    "Range",
    "Stream",
    "StrView",
    "TextBuilder",
    "Task",
    "Tasks",
    "Channel",
    "Sender",
    "Receiver",
    "Listener",
    "Connection",
    "UdpSocket",
    "Ptr",
    "Error",
    "ParseError",
    "InvariantError",
    "SizeError",
    "MemoryError",
    "CliError",
    "LibraryError",
    "Regex",
    "Self",
    "Display",
    "Drop",
    "Columns",
    "Pipeline",
    "Add",
    "Sub",
    "Mul",
    "Div",
    "Rem",
    "MatMul",
    "Neg",
    "Pow",
    "Comparable",
    "Compare",
    "BitAnd",
    "BitOr",
    "BitNot",
    "BitXor",
    "Shl",
    "Shr",
    "Index",
    "IndexSet",
    "Slice",
    "Number",
    "Floating",
    "Unknown",
];

/// The built-in types no program may declare again (spec 1.15): the basic
/// ones every other file's code relies on. A file's own type wins over
/// any other of [`TYPES`], as `Task` or `Range`.
pub const FIXED_TYPES: &[&str] = &[
    "Int", "Int8", "Int16", "Int32", "UInt8", "UInt16", "UInt32", "UInt64", "UInt", "Float",
    "Float32", "Decimal", "BigInt", "Bool", "Char", "String", "Bytes", "Unknown", "Self",
];

/// Parts of a built-in capability that the whole doesn't cover: each is
/// written by its own name, and covers its own parts (spec 8.1, 14.25,
/// decision 0112): `System` doesn't cover `System.critical.read`.
pub const APART: &[&str] = &["System.critical"];

/// Whether capability `granted` covers `cap`: itself or one of its parts
/// (`Fs` covers `Fs.read`), but never across a part kept apart.
pub fn cap_covers(granted: &str, cap: &str) -> bool {
    let mut c = cap;
    loop {
        if c == granted {
            return true;
        }
        if APART.contains(&c) {
            return false;
        }
        match c.rsplit_once('.') {
            Some((whole, _)) => c = whole,
            None => return false,
        }
    }
}

/// Built-in capabilities (spec 8.1).
pub const CAPABILITIES: &[&str] = &[
    "Console",
    "Fs",
    "Net",
    "Env",
    "Clock",
    "Random",
    "Ai",
    "Foreign",
    "Clipboard",
    "Serial",
    "Approvals",
    "Agents",
    "Window",
    "Input",
    "Process",
    "System",
    "Audio",
    "Microphone",
    "Keychain",
    "Gpu",
];

/// Prelude functions (spec 10.2), the embedded files (10.16), a hook's
/// `site_id` (3.11), `reveal` (8.7) and the `unsafe` memory functions
/// (6.4). A program can't declare one again (1.15).
pub const FUNCTIONS: &[&str] = &[
    "print",
    "debug",
    "ask",
    "panic",
    "env",
    "embed",
    "embed_text",
    "embed_dir",
    "site_id",
    "reveal",
    "alloc",
    "free",
];

/// Functions only the standard library's `std.log` (14.12), `std.test`
/// (14.7), `std.random` (14.15) and `std.tensor` (14.33, 5.10) may call:
/// a program may use these names.
pub(crate) const STD_ONLY: &[&str] = &[
    "log_write",
    "test_random",
    "random_bits",
    "random_ints",
    "room_for",
];

/// Functions available only inside an agent's `limit` rules (spec 8.3).
pub(crate) const LIMIT_FUNCTIONS: &[&str] = &["sum", "count", "tokens", "cost", "held"];

#[cfg(test)]
mod tests {
    use super::cap_covers;

    #[test]
    fn a_capability_covers_its_parts_but_not_the_critical_ones() {
        for (granted, cap, covers) in [
            ("Fs", "Fs.read", true),
            ("Fs.read", "Fs", false),
            ("System", "System", true),
            ("System", "System.critical.read", false),
            ("System", "System.critical", false),
            ("System.critical", "System.critical.write", true),
            ("System.critical.read", "System.critical.read", true),
            ("System.critical.read", "System.critical.write", false),
        ] {
            assert_eq!(cap_covers(granted, cap), covers, "{granted} covers {cap}");
        }
    }
}
