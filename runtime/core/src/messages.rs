// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The texts of panics and warnings both engines show alike: full and
//! limited collections (spec 2.2, 2.9), indexes past the end,
//! `Shared` values a cycle kept alive (spec 6.2), and memory a program
//! can't have (spec 5.10).

/// The line for `n` `Shared` values made at `place` (`main.kav:9`) that
/// a cycle kept alive to the end of the program (spec 6.2).
pub fn leak_message(n: usize, place: &str) -> String {
    match n {
        1 => format!("leak: a `Shared` value made at {place} was never freed: a cycle keeps it"),
        n => format!(
            "leak: {n} `Shared` values made at {place} were never freed: a cycle keeps them"
        ),
    }
}

/// Printed after the leaks, once.
pub const LEAK_HINT: &str = "  make the link back a `Weak`, so no cycle forms (spec 6.2)";

/// The most entries `capacity(n)` may ask for (spec 2.2): a limit is kept
/// in 32 bits.
pub const MAX_CAPACITY: i64 = 4_294_967_294;

/// The panic of adding to a full `what` ("list", "map", "set") whose
/// limit is in its type or made by `capacity(n)` (spec 2.2).
pub fn full_panic(what: &str, n: usize) -> String {
    format!("the {what} is full (max {n})")
}

/// The panic of `capacity(n)` given more first entries than `n`, or a
/// number above `MAX_CAPACITY` (spec 2.2).
pub fn capacity_panic(kind: &str, n: i64, first: usize) -> String {
    if n > MAX_CAPACITY {
        return format!("capacity {n} is more than {MAX_CAPACITY}");
    }
    format!("`{kind}.capacity({n})` was given {first} first entries")
}

/// The `SizeError` of `try List<Int, max: 2>(xs)` and the other
/// conversions into a type with numbers (spec 2.9): `what` ("list",
/// "dict", "set", "bytes") of `count` entries doesn't fit type `shown`.
pub fn size_error(what: &str, count: usize, shown: &str) -> String {
    let s = if count == 1 { "" } else { "s" };
    match what {
        "bytes" => format!("{count} byte{s} don't fit `{shown}`"),
        "dict" => format!("a dict of {count} key{s} doesn't fit `{shown}`"),
        "set" => format!("a set of {count} value{s} doesn't fit `{shown}`"),
        _ => format!("a list of {count} item{s} doesn't fit `{shown}`"),
    }
}

/// The panic of text of `len` bytes given to a `String<max: n>` (spec
/// 2.1). A board writes the same words (`kavach_kir::by_value`).
pub fn text_too_long(len: usize, n: i64) -> String {
    let s = if len == 1 { "" } else { "s" };
    format!("text of {len} byte{s} doesn't fit String<max: {n}>")
}

/// The panic of index `i` past the end of a list of `n` items.
pub fn list_index_panic(i: i128, n: usize) -> String {
    let items = if n == 1 { "item" } else { "items" };
    format!("index {i} is out of range: the list has {n} {items}")
}

/// Which of a list's `n` items `xs.remove_many(places)` takes out (spec
/// 2.2), or its panic: the first position that is out of range, as
/// `xs[i]`'s, or given a second time.
pub fn taken_out(places: impl Iterator<Item = i128>, n: usize) -> Result<Vec<bool>, String> {
    let mut taken = vec![false; n];
    for i in places {
        let slot = usize::try_from(i).ok().and_then(|at| taken.get_mut(at));
        match slot {
            None => return Err(list_index_panic(i, n)),
            Some(true) => return Err(format!("`remove_many` was given position {i} twice")),
            Some(slot) => *slot = true,
        }
    }
    Ok(taken)
}

/// The panic of index `i` past the end of `n` bytes.
pub fn bytes_index_panic(i: i128, n: usize) -> String {
    if n == 1 {
        return format!("index {i} is out of range: there is 1 byte");
    }
    format!("index {i} is out of range: there are {n} bytes")
}

/// The panic of a write of `size` bytes at `at` that doesn't fit in `n`
/// bytes (`b.write<T>`, spec 2.13).
pub fn bytes_write_panic(at: i128, size: usize, n: usize) -> String {
    let there = match n {
        1 => "there is 1 byte".to_string(),
        n => format!("there are {n} bytes"),
    };
    format!("a write of {size} bytes at {at} is out of range: {there}")
}

/// The `MemoryError` of `room_for(n)`, the memory of a tensor's numbers
/// asked for at once, when the system won't give it (spec 5.10).
pub fn no_room(n: usize) -> String {
    format!("out of memory: no room for {n} items")
}

/// The most places a channel made with `one_sender: true` has: they are
/// all made with the channel, 1 GB of them.
pub const ONE_SENDER_PLACES: i64 = 1 << 27;

/// The panic of a one-sender channel with more places than that (spec 9.4).
pub fn one_sender_panic(n: i128) -> String {
    format!("out of memory: a one-sender channel has at most {ONE_SENDER_PLACES} places, not {n}")
}

/// What a range's `to_list()` past 1 GB says after its count (spec
/// 5.10): the streamed form, a chain, which needs no list.
pub const RANGE_LIST_HELP: &str = " numbers of a range: a chain reads them one at a time, as (a..b).map(f).sum() does, with no list";

/// The panic of `gpu.run(f, n, …)` with an `n` a GPU can't count to
/// (spec 15.7): a contract of the call.
pub const GPU_RUN_COUNT: &str =
    "contract failed: require n >= 0 and n <= 2147483647, the numbers gpu.run gives a kernel";

/// The panic of `gpu.<call>` where the program's GPU lacks `feature`, a
/// field of `GpuFeatures` (spec 15.8).
pub fn gpu_feature_panic(call: &str, feature: &str) -> String {
    format!(
        "gpu.{call} needs {feature}, which this program's GPU doesn't have: check gpu.features().{feature} first"
    )
}

/// The panic of `gpu.run(f, n, …, group: size)` with a size a GPU can't
/// run, or an `n` that isn't a whole number of groups (spec 15.9).
pub const GPU_RUN_GROUPS: &str = "contract failed: require group >= 1 and group <= 256 and n % group == 0, the groups gpu.run runs";
