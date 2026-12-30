// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The names a record or a variant is made with: its own and its fields',
//! with their JSON names. Each declaration's are made once, the first time
//! a value of it is made, and every later value shares them, so making a
//! record allocates no name.

use crate::fast_map::FastMap;
use crate::tables::Tables;
use crate::value::{Field, Value};
use std::cell::RefCell;
use std::rc::Rc;

/// The names of one record type or one variant.
pub(crate) struct Shape {
    pub(crate) name: Rc<str>,
    fields: Box<[FieldNames]>,
}

/// A declared field's name, its name in JSON when it has one, and whether
/// it holds a stream.
type FieldNames = (Rc<str>, Option<Rc<str>>, bool);

impl Shape {
    /// The names of a declaration named `name`, with the fields `declared`.
    pub(crate) fn new(name: &str, declared: &[kavach_ast::Field]) -> Shape {
        let fields = (declared.iter())
            .map(|f| {
                let json = f.json.first().map(|j| Rc::from(j.name.as_str()));
                let stream = crate::json::names::is_stream(&f.ty);
                (Rc::from(f.name.name.as_str()), json, stream)
            })
            .collect();
        Shape {
            name: Rc::from(name),
            fields,
        }
    }

    /// Declared field `i`, `f`, holding `value`.
    pub(crate) fn field<'a>(&self, i: usize, f: &kavach_ast::Field, value: Value<'a>) -> Field<'a> {
        let (name, json, stream) = &self.fields[i];
        Field {
            name: Rc::clone(name),
            value,
            secret: f.is_secret,
            stream: *stream,
            json: json.clone(),
        }
    }
}

/// The shapes made so far, by the address of their declaration: a type's
/// for a record, a variant's for a variant. The declarations live as long
/// as the program's tables, so no two share an address.
pub(crate) type Shapes = RefCell<FastMap<usize, Rc<Shape>>>;

impl Tables<'_> {
    /// The shape of the declaration at address `key`, named `name`, with
    /// the fields `declared`.
    pub(crate) fn shape(
        &self,
        key: usize,
        name: &str,
        declared: &[kavach_ast::Field],
    ) -> Rc<Shape> {
        if let Some(s) = self.shapes.borrow().get(&key) {
            return Rc::clone(s);
        }
        let shape = Rc::new(Shape::new(name, declared));
        self.shapes.borrow_mut().insert(key, Rc::clone(&shape));
        shape
    }
}

#[cfg(test)]
mod tests {
    use crate::interp::Interp;
    use crate::value::Value;
    use std::rc::Rc;

    #[test]
    fn records_of_one_type_share_their_names() {
        let src = "type Item {\n    name: String\n    price: Int\n}\n\nprint(Item(name: \"soda\", price: 2).price)\n";
        let program = kavach_driver::compile(src, "shapes.kav", Default::default());
        let mut i = Interp::new(&program);
        let item_type = i.records.iter().find(|(_, d)| d.name.name == "Item");
        let def = *item_type.expect("a record").0;
        let at = kavach_ast::Span { start: 0, end: 0 };
        let mut item = |n: &str| {
            let args = vec![(Some("name"), i.str_value(n)), (Some("price"), Value::Unit)];
            match i.construct(def, None, args, at) {
                Ok(Value::Record { name, fields, .. }) => (name, fields),
                _ => panic!("a record"),
            }
        };
        let ((na, fa), (nb, fb)) = (item("soda"), item("muffin"));
        assert!(Rc::ptr_eq(&na, &nb));
        assert!(Rc::ptr_eq(&fa[0].name, &fb[0].name));
        assert_eq!(&*fb[1].name, "price");
    }
}
