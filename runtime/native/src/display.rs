// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Printing values in native code. Printing follows spec 1.11 and must
//! match the interpreter (`compiler/interp/src/value.rs`). Equality,
//! ordering and hashing are in `equality.rs`.

use crate::heap::{Data, items_of, obj, shape, str_of, with_str};
use crate::rt::format_float;
use kavach_kir::{FieldShape, Shape, Type};
use kavach_runtime_core::Decimal;

/// The `Float32` in a slot: its 32 bits, zero-extended.
pub fn f32_of(slot: i64) -> f32 {
    f32::from_bits(slot as u32)
}

/// A `Float32` as a slot.
pub fn f32_slot(f: f32) -> i64 {
    i64::from(f.to_bits())
}

/// How `print` shows a value: text as is at the top, everything else (and
/// text inside collections) the way it is written in code.
pub fn display(slot: i64, ty: Type, top: bool) -> String {
    let mut out = String::new();
    show(&mut out, slot, ty, top);
    crate::walks::end_shown(&mut out);
    out
}

/// Appends `display(slot, ty, top)` to `out`: one text for all levels of a
/// value, so a deep one takes time in proportion to its size.
pub(crate) fn show(out: &mut String, slot: i64, ty: Type, top: bool) {
    match ty {
        Type::F64 => out.push_str(&format_float(f64::from_bits(slot as u64))),
        Type::F32 => out.push_str(&kavach_runtime_core::format_float32(f32_of(slot))),
        Type::Bool => out.push_str(if slot != 0 { "true" } else { "false" }),
        Type::Char => {
            let c = char::from_u32(slot as u32).unwrap_or('?');
            if top {
                out.push(c);
            } else {
                out.push_str(&kavach_runtime_core::quoted(&c.to_string(), '\''));
            }
        }
        Type::Unit => out.push_str("()"),
        // Past 1 GB of text, or nested too deeply: what shows it panics
        // (`walks.rs`).
        Type::Ref(_) if crate::walks::too_long(out.len()) || crate::walks::too_deep() => {}
        Type::Ref(id) => {
            match crate::rt_display::own_form(slot, id) {
                Some(text) => out.push_str(&text),
                None => show_ref(out, slot, ty, top),
            }
            crate::walks::too_long(out.len());
        }
        t if t.is_signed() => out.push_str(int_text(&mut [0; 21], slot.unsigned_abs(), slot < 0)),
        _ => out.push_str(int_text(&mut [0; 21], slot as u64, false)),
    }
}

/// Appends `display(slot, ty, true)` to `out`; numbers, booleans,
/// characters and text are written straight in, with no temporary text.
pub fn append_display(out: &mut crate::text::Text, slot: i64, ty: Type) {
    match ty {
        Type::Bool => out.push_str(if slot != 0 { "true" } else { "false" }),
        Type::Char => out.push_str(
            char::from_u32(slot as u32)
                .unwrap_or('?')
                .encode_utf8(&mut [0; 4]),
        ),
        Type::F64 | Type::F32 | Type::Unit => out.push_str(&display(slot, ty, true)),
        Type::Ref(_) if *shape(ty) == Shape::Str => with_str(slot, |t| out.push_str(t)),
        Type::Ref(_) => out.push_str(&display(slot, ty, true)),
        t if t.is_signed() => {
            if slot < 0 {
                out.push_str("-");
            }
            push_digits(out, slot.unsigned_abs());
        }
        _ => push_digits(out, slot as u64),
    }
}

/// Appends the decimal digits of `n`, written backwards into a small
/// buffer (faster than the general formatter, which `"{i}"` calls a lot).
fn push_digits(out: &mut crate::text::Text, n: u64) {
    out.push_str(int_text(&mut [0; 21], n, false));
}

/// Whole number `n` (its magnitude, with `negative` its sign) as text,
/// written backwards into `buf`.
pub(crate) fn int_text(buf: &mut [u8; 21], mut n: u64, negative: bool) -> &str {
    let mut at = buf.len();
    loop {
        at -= 1;
        buf[at] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    if negative {
        at -= 1;
        buf[at] = b'-';
    }
    // SAFETY: the buffer holds only the ASCII digits and sign written above.
    #[allow(unsafe_code)]
    unsafe {
        std::str::from_utf8_unchecked(&buf[at..])
    }
}

/// How `print` and `main`'s error report show an error (spec 5.5).
pub fn show_error(p: i64) -> String {
    let text = display(p, obj(p).ty(), true);
    // It is shown as far as it went: no panic over an error's report.
    match kavach_runtime_core::walks::take_stopped() {
        Some(_) => text + "…",
        None => text,
    }
}

pub fn decimal_of(p: i64) -> Decimal {
    match &*crate::heap::data(p).borrow() {
        Data::Decimal(d) => **d,
        _ => Decimal::from_int(0),
    }
}

/// The scalar inside a boxed optional.
pub fn boxed(p: i64) -> i64 {
    match &*crate::heap::data(p).borrow() {
        Data::Boxed(v) => *v as i64,
        _ => 0,
    }
}

/// Appends the `n` parts `part` writes, with `, ` between them.
fn joined(out: &mut String, n: usize, mut part: impl FnMut(&mut String, usize)) {
    for i in 0..n {
        if i > 0 {
            out.push_str(", ");
        }
        part(out, i);
    }
}

fn show_ref(out: &mut String, p: i64, ty: Type, top: bool) {
    if p != 0
        && let Data::Context(c) = &*crate::heap::data(p).borrow()
    {
        // An empty `context` adds nothing (spec 5.7).
        if !c.0.is_empty() {
            out.push_str(&c.0);
            out.push_str(": ");
        }
        let error = c.1 as i64;
        return show(out, error, obj(error).ty(), true);
    }
    match shape(ty) {
        // An interface value prints as its concrete value (spec 2.15).
        Shape::Iface { .. } => {
            let s = items_of(p);
            show(out, s[0] as i64, crate::rt::type_of(s[1] as i64), top);
        }
        Shape::Optional(_) if p == 0 => out.push_str("none"),
        Shape::Optional(inner) if inner.is_ref() => show(out, p, *inner, top),
        Shape::Optional(inner) => show(out, boxed(p), *inner, top),
        Shape::Decimal => out.push_str(&crate::rt_big_decimal::show(p)),
        Shape::BigInt => out.push_str(&crate::rt_bigint::show(p)),
        Shape::Regex => out.push_str(&format!("Regex({:?})", crate::opaque::describe(p))),
        // A number in a type (spec 2.9) is no value's type.
        Shape::Num(n) => out.push_str(&n.to_string()),
        Shape::Whole { .. } => out.push('?'),
        // Any error: the object knows its own type.
        Shape::Error => show(out, p, obj(p).ty(), top),
        Shape::Str if top => with_str(p, |s| crate::walks::push_shown(out, s)),
        Shape::Bytes => crate::rt_bytes::with_bytes(p, |b| {
            let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
            out.push_str(&format!("Bytes({hex})"));
        }),
        Shape::Str => crate::walks::push_shown(out, &kavach_runtime_core::quoted(&str_of(p), '"')),
        Shape::List(t) => {
            let items = items_of(p);
            out.push('[');
            joined(out, items.len(), |out, i| {
                show(out, items[i] as i64, *t, false);
            });
            out.push(']');
        }
        Shape::Tuple(ts) => {
            let items = items_of(p);
            out.push('(');
            joined(out, items.len().min(ts.len()), |out, i| {
                show(out, items[i] as i64, ts[i], false);
            });
            out.push(')');
        }
        Shape::Map(k, v) => {
            let items = items_of(p);
            // As a map is written (spec 2.2, decision 0129).
            if items.is_empty() {
                return out.push_str("{:}");
            }
            out.push('{');
            joined(out, items.len() / 2, |out, i| {
                show(out, items[i * 2] as i64, *k, false);
                out.push_str(": ");
                show(out, items[i * 2 + 1] as i64, *v, false);
            });
            out.push('}');
        }
        // As `<function>` is: not values to read (spec 1.11).
        Shape::Shared(_) if crate::send::is_weak(p) => out.push_str("<Weak>"),
        Shape::Shared(_) => out.push_str("<Shared>"),
        Shape::Func(..) | Shape::Closure(_) => out.push_str("<function>"),
        Shape::Task(_) => out.push_str("<Task>"),
        Shape::Reader(_) => out.push_str("<Stream>"),
        Shape::Socket if crate::rt_task_owners::is_tasks(p) => out.push_str("<Tasks>"),
        Shape::Socket => out.push_str("Socket"),
        Shape::Channel(_) if matches!(&*crate::heap::data(p).borrow(), Data::Receiver(_)) => {
            out.push_str("<Receiver>");
        }
        Shape::Channel(_) => out.push_str("<Sender>"),
        Shape::Set(t) => {
            let items = items_of(p);
            out.push_str("Set.of(");
            joined(out, items.len().div_ceil(2), |out, i| {
                show(out, items[i * 2] as i64, *t, false);
            });
            out.push(')');
        }
        // A sealed value prints as its value, never its key (decision 0169).
        Shape::Record { name, fields, .. } if name == kavach_kir::SEALED => {
            show(out, crate::heap::slots(p)[0] as i64, fields[0].ty, top);
        }
        // A range held in a value, as the interpreter shows it (spec 2.2).
        Shape::Record { name, fields, .. } if name == kavach_kir::RANGE => {
            let (start, end) = range_ends(p, fields[0].ty);
            let item = fields[0].ty;
            let bits = item.bits() - u32::from(item.is_signed());
            // Its end left out, unless that end wouldn't fit the type.
            if end > (1i128 << bits) - 1 {
                out.push_str(&format!("{start}..={}", end - 1));
            } else {
                out.push_str(&format!("{start}..{end}"));
            }
        }
        // A `partial` value: the fields given or cleared (spec 2.24).
        Shape::Record { name, fields, .. } if kavach_kir::is_partial(name) => {
            let given = crate::rt_partial::given(fields, &items_of(p));
            out.push('(');
            joined(out, given.len(), |out, i| {
                show_field(out, given[i].0, given[i].1);
            });
            out.push(')');
        }
        Shape::Record { name, fields, .. } => show_fields(out, name, fields, &items_of(p)),
        // A `Json` prints as compact JSON text (spec 2.12).
        Shape::Union { .. } if crate::rt_json::is_json(ty) => {
            crate::rt_json_write::append(out, p, ty);
        }
        // An inline union prints as its member (spec 2.6).
        Shape::Union { name, variants } if kavach_kir::is_inline_union(name) => {
            let variant = crate::heap::tag_of(p) as usize;
            show(
                out,
                items_of(p)[0] as i64,
                variants[variant].fields[0].ty,
                top,
            );
        }
        Shape::Union { variants, .. } => {
            let variant = &variants[crate::heap::tag_of(p) as usize];
            show_fields(out, &variant.name, &variant.fields, &items_of(p));
        }
    }
}

/// The start and the end, left out, of `p`, a range held in a value of
/// numbers of type `item` (spec 2.2, `kavach_kir::RANGE`). An inclusive
/// end is one more, which may not fit `item`, so both are `i128`s:
/// printing, `==` and hashing read a range so, as the interpreter does.
pub(crate) fn range_ends(p: i64, item: Type) -> (i128, i128) {
    let s = items_of(p);
    let wide = |slot: u64| {
        if item.is_signed() {
            i128::from(slot as i64)
        } else {
            i128::from(slot)
        }
    };
    (wide(s[0]), wide(s[1]) + i128::from(s[2] != 0))
}

fn show_fields(out: &mut String, name: &str, fields: &[FieldShape], items: &[u64]) {
    out.push_str(name);
    if fields.is_empty() {
        return;
    }
    out.push('(');
    joined(out, fields.len().min(items.len()), |out, i| {
        show_field(out, &fields[i], items[i]);
    });
    out.push(')');
}

/// Appends `name: value`, a `secret` field's value hidden.
fn show_field(out: &mut String, f: &FieldShape, slot: u64) {
    out.push_str(&f.name);
    out.push_str(": ");
    match f.secret {
        true => out.push_str("<secret>"),
        false => show(out, slot as i64, f.ty, false),
    }
}
