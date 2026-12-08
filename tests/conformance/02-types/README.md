# 2. Types

Conformance tests for spec chapter [2. Types](../../../docs/spec/02-types/README.md). Format: [../README.md](../README.md).

The tests are listed in six files, by section:

| Area | Sections | List |
|---|---|---|
| Built-in types: numbers, `Char`, `String`, conversions | 2.1 | [built-in-types.md](built-in-types.md) |
| `Bytes`: raw data, read and written as numbers | 2.13 | [bytes.md](bytes.md) |
| Operators, indexing and slicing for a program's own types | 2.16 | [operators.md](operators.md) |
| `Unknown`: one value of any type | 2.23 | [unknown.md](unknown.md) |
| Types made from other types: `without`, `only` | 2.24 | [types-made-from-types.md](types-made-from-types.md) |
| The other types | 2.2 to 2.20, but 2.13 | Below |

## The other types

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 2.2 | [collections-change-in-place.kav](collections-change-in-place.kav) | `items[i] = v`, `map[key] = v`, `push` and `remove` change a `let` collection, also inside a field. | runs |
| 2.2 | [an-empty-sum-is-zero-of-its-type.kav](an-empty-sum-is-zero-of-its-type.kav) | An empty list's `sum` is the zero of the lambda's result type: `0`, or `0.0` for `Float` and `Float32`. | runs |
| 2.2 | [list-and-map-access.kav](list-and-map-access.kav) | list.get(i) and map[key] return optionals. | runs |
| 2.2 | [a-list-mapped-into-itself-keeps-its-copies.kav](a-list-mapped-into-itself-keeps-its-copies.kav) | `xs = xs.map(f)` gives `xs` the new items and leaves every copy of the old list as it was. | runs |
| 2.2 | [maps-keep-insertion-order.kav](maps-keep-insertion-order.kav) | Maps keep insertion order when iterated. | runs |
| 2.2 | [map-keys-read-from-lists-of-text.kav](map-keys-read-from-lists-of-text.kav) | A map with text keys finds a key read from a list of text, short or long. | runs |
| 2.2 | [map-keys-set-from-lists-of-text.kav](map-keys-set-from-lists-of-text.kav) | `m[xs[i]] = v` with a key read from a list of text sets a key already there and adds a new one, short or long, leaving the list and copies of the map as they were. | runs |
| 2.2 | [filter-keeps-text-items.kav](filter-keeps-text-items.kav) | `filter` over a list of text keeps the items its test holds for, as they are, short or long, ASCII or not; `count` and `any` test each item the same way, with `starts_with`, `ends_with`, `contains`, `==` and `!=`. | runs |
| 2.17 | [matmul-is-not-for-numbers.kav](matmul-is-not-for-numbers.kav) | `@` on numbers is a compile error that says to use `*`. | compile error |
| 2.17 | [std-matrix-is-gone.kav](std-matrix-is-gone.kav) | `use std.matrix` is a compile error that names `std.tensor`. | compile error |
| 2.17 | [the-matrix-type-is-gone.kav](the-matrix-type-is-gone.kav) | Writing the type `Matrix<T>` is a compile error that names `Tensor<T, dims: 2>`. | compile error |
| 2.12 | [json-decode-of-a-generic-is-checked-where-it-is-used.kav](json-decode-of-a-generic-is-checked-where-it-is-used.kav) | `json.decode<T>` of a type parameter is a compile error at the generic call that gives it a type holding a function, through other generic functions too. | compile error |
| 2.12 | [json-decode-in-a-generic-method-is-checked-where-it-is-used.kav](json-decode-in-a-generic-method-is-checked-where-it-is-used.kav) | A generic method reading its type parameter from JSON is checked at each call. | compile error |
| 2.12 | [json-decode-fills-in-a-generic-type.kav](json-decode-fills-in-a-generic-type.kav) | `json.decode<Box<Yes>>` decodes a generic record or union with its type arguments put in for its parameters. | runs |
| 2.12 | [json-schema-marks-secret-fields.kav](json-schema-marks-secret-fields.kav) | `json.schema<T>()` marks a `secret` field `"writeOnly": true`. | runs |
| 2.12 | [json-decode-texts-reads-each-field-by-its-type.kav](json-decode-texts-reads-each-field-by-its-type.kav) | `json.decode_texts<T>(names, texts)` reads each field's text as its type reads text, strictly; a field not named takes its default, a `none` text is `none`, and a text that doesn't fit is a problem at its field. | runs |
| 2.12 | [json-encode-texts-writes-fields-as-print-does.kav](json-encode-texts-writes-fields-as-print-does.kav) | `json.encode_texts(value)` gives each field of a record, in the order written, as `print` writes it: `none` for a `none`, `<secret>` for a secret field. | runs |
| 2.12 | [json-decode-fields-reads-each-value-as-decode-value-does.kav](json-decode-fields-reads-each-value-as-decode-value-does.kav) | `json.decode_fields<T>(names, values)` reads field `names[i]` from `values[i]` as `json.decode_value<T>` reads an object of them: defaults, problems at each field, and `unknown:` as there. | runs |
| 2.12 | [json-decode-fields-refuses-a-name-given-twice.kav](json-decode-fields-refuses-a-name-given-twice.kav) | A name given twice to `json.decode_fields` is a problem at that name, and nothing more is read. | runs |
| 2.12 | [json-decode-fields-of-lists-of-different-lengths-panics.kav](json-decode-fields-of-lists-of-different-lengths-panics.kav) | `json.decode_fields` takes as many values as names: lists of different lengths are a panic. | panic |
| 2.12 | [json-decode-fills-defaults-beside-a-float32.kav](json-decode-fills-defaults-beside-a-float32.kav) | Decoding fills in a record's defaults whatever its other fields' types, a `Float32` field among them. | runs |
| 2.12 | [json-decode-refuses-null-in-a-field-with-a-default.kav](json-decode-refuses-null-in-a-field-with-a-default.kav) | A field set to `null` is not missing: `json.decode` refuses it in a field that isn't optional, even one with a default (only `ask` reads it as missing, 8.4). | runs |
| 2.2 | [push-needs-a-var.kav](push-needs-a-var.kav) | Methods that change a collection (`push`, `remove`) need a `let`. | compile error |
| 2.2 | [lists-hold-any-text.kav](lists-hold-any-text.kav) | A list of text gives back every item as it was put in, short or long, ASCII or not, and copies of the list are independent. | runs |
| 2.2 | [capacity-holds-at-most-n.kav](capacity-holds-at-most-n.kav) | `List.capacity(n)`, `Map.capacity(n)` and `Set.capacity(n)` hold at most `n` entries; `is_full()`; first entries; below 0 counts as 0. | runs |
| 2.2 | [capacity-full-list-panics.kav](capacity-full-list-panics.kav) | Adding to a full list made by `List.capacity(n)` panics. | panic |
| 2.2 | [capacity-full-map-panics.kav](capacity-full-map-panics.kav) | A new key in a full map panics; changing a key it holds does not. | panic |
| 2.2 | [capacity-full-set-panics.kav](capacity-full-set-panics.kav) | A new item in a full set panics; adding one it holds does not. | panic |
| 2.2 | [capacity-too-many-first-entries-panics.kav](capacity-too-many-first-entries-panics.kav) | `capacity(n, first)` with more first entries than `n` panics. | panic |
| 2.2 | [capacity-mixed-and-nested.kav](capacity-mixed-and-nested.kav) | Items of different kinds through a union, collections with limits inside others; a copy keeps the limit, `xs + ys` has none. | runs |
| 2.2 | [capacity-copy-keeps-limit-panics.kav](capacity-copy-keeps-limit-panics.kav) | A copy keeps the limit. | panic |
| 2.2 | [capacity-kept-by-plus-equals-panics.kav](capacity-kept-by-plus-equals-panics.kav) | `xs += ys` keeps the limit, in a variable or a field. | panic |
| 2.2 | [ring-keeps-the-last-n.kav](ring-keeps-the-last-n.kav) | `Ring.capacity(n)` keeps the last `n` items pushed, oldest first; first items beyond `n` keep the last `n`. | runs |
| 2.2 | [ring-holds-records.kav](ring-holds-records.kav) | A ring holds records and text, and may be a record field. | runs |
| 2.2 | [ring-is-not-a-list.kav](ring-is-not-a-list.kav) | `Ring<T>` is not a list: a function that takes `[T]` is not given one. | compile error |
| 2.2 | [a-limit-in-the-type-holds-at-most-max.kav](a-limit-in-the-type-holds-at-most-max.kav) | `[T]<max: n>`, `{K: V}<max: n>` and `Set<T, max: n>` hold at most `n` entries; `is_full()` says when; equal set values count once. | runs |
| 2.2 | [a-push-past-a-limit-in-the-type-panics.kav](a-push-past-a-limit-in-the-type-panics.kav) | A `push` past the `max` in a list's type panics. | panic |
| 2.2 | [a-literal-longer-than-max-is-an-error.kav](a-literal-longer-than-max-is-an-error.kav) | A literal with more entries than the `max` in its type is a compile error. | compile error |
| 2.2 | [a-limit-may-leave-out-item-types.kav](a-limit-may-leave-out-item-types.kav) | `List<max: n>`, `Dict<max: n>` and `Set<max: n>` leave out their item types, which are inferred. | runs |
| 2.2 | [a-limit-past-the-largest-is-an-error.kav](a-limit-past-the-largest-is-an-error.kav) | A limit in a type is from 0 to 4,294,967,294. | compile error |
| 2.2 | [a-limit-goes-after-the-list-type.kav](a-limit-goes-after-the-list-type.kav) | `[Int, max: 2]` is a compile error that shows `[Int]<max: 2>`. | compile error |
| 2.9 | [a-number-in-a-type-has-a-name.kav](a-number-in-a-type-has-a-name.kav) | A number in a type without its name is a compile error that shows the name. | compile error |
| 2.2 | [a-fixed-length-list-has-no-push.kav](a-fixed-length-list-has-no-push.kav) | A list of fixed length (`len`) can't `push`, `pop`, `remove` or `+=`. | compile error |
| 2.2 | [a-fixed-length-index-past-the-end-is-an-error.kav](a-fixed-length-index-past-the-end-is-an-error.kav) | An index written as a number past a list's `len` is a compile error. | compile error |
| 2.2 | [a-fixed-length-literal-has-len-items.kav](a-fixed-length-literal-has-len-items.kav) | A literal given for `[T]<len: n>` must have exactly `n` items. | compile error |
| 2.2 | [a-fixed-length-list-is-filled.kav](a-fixed-length-list-is-filled.kav) | `List<T, len: n>.filled(v)` makes exactly `n` items, each `v`, with no `try`; `n` may be a number parameter. | runs |
| 2.2 | [a-plain-list-becomes-limited-only-through-try.kav](a-plain-list-becomes-limited-only-through-try.kav) | A plain list given where a limited one is expected is a compile error: it takes `try`. | compile error |
| 2.9 | [a-conversion-into-a-limit-needs-try.kav](a-conversion-into-a-limit-needs-try.kav) | `List<Int, max: 2>(xs)` without `try` or `catch` is a compile error. | compile error |
| 2.9 | [try-into-a-limit-fails-with-a-size-error.kav](try-into-a-limit-fails-with-a-size-error.kav) | `try List<Int, max: 2>(xs)` fails with a `SizeError` when `xs` doesn't fit; one that fits keeps the limit. | runs |
| 2.2 | [a-limited-list-fits-where-a-plain-one-is-expected.kav](a-limited-list-fits-where-a-plain-one-is-expected.kav) | A list with a limit may be given where a plain list is expected, and keeps its limit. | runs |
| 2.9 | [two-numbers-make-two-types.kav](two-numbers-make-two-types.kav) | A type given where the same type with other numbers is expected is a compile error. | compile error |
| 2.2 | [capacity-with-a-known-number-is-an-error.kav](capacity-with-a-known-number-is-an-error.kav) | `List.capacity(5)` with a number known while compiling is a compile error naming `List<max: 5>`. | compile error |
| 2.2 | [a-ring-in-its-type-keeps-the-last-n.kav](a-ring-in-its-type-keeps-the-last-n.kav) | `Ring<T, max: n>` keeps the last `n` items; `Ring()` takes its size from its type, and `Ring<T, max: n>(items)` keeps the last `n` of them. | runs |
| 2.2 | [a-ring-pushed-many-times-keeps-its-order.kav](a-ring-pushed-many-times-keeps-its-order.kav) | A ring pushed onto many times after it is full keeps the last `n` items, oldest first, however it is read: items, `for`, `contains`, `to_list`, printing, comparing and copies, for rings of small numbers too. | runs |
| 2.2 | [a-ring-sent-to-a-task-keeps-its-size.kav](a-ring-sent-to-a-task-keeps-its-size.kav) | A ring given to another task, through a spawn or a channel, keeps its size there. | runs |
| 2.2 | [a-limited-dict-sent-to-a-task-keeps-its-limit.kav](a-limited-dict-sent-to-a-task-keeps-its-limit.kav) | A dict made with a limit and given to another task keeps its limit there. | runs |
| 2.9 | [a-type-takes-number-parameters.kav](a-type-takes-number-parameters.kav) | A program's own type may take numbers, named after its types; inside, a number parameter is a constant `Int`. | runs |
| 2.9 | [number-arguments-are-named-in-any-order.kav](number-arguments-are-named-in-any-order.kav) | Number arguments go by name, in any order: the names count, not the order. | runs |
| 2.9 | [a-number-argument-without-its-name-is-an-error.kav](a-number-argument-without-its-name-is-an-error.kav) | `Grid<Float, 2, 3>` is a compile error that shows `width: 2, height: 3`. | compile error |
| 2.9 | [a-type-argument-with-a-name-is-an-error.kav](a-type-argument-with-a-name-is-an-error.kav) | A type argument written with a name is a compile error. | compile error |
| 2.9 | [a-missing-number-argument-is-an-error.kav](a-missing-number-argument-is-an-error.kav) | A number parameter with no default must be given where the type is written. | compile error |
| 2.9 | [a-number-parameter-may-have-a-default.kav](a-number-parameter-may-have-a-default.kav) | A number parameter may have a default, used when it isn't given. | runs |
| 2.9 | [a-number-argument-known-only-while-running-is-an-error.kav](a-number-argument-known-only-while-running-is-an-error.kav) | A number argument is a literal, a constant or a number parameter; a variable is a compile error. | compile error |
| 2.9 | [a-number-argument-may-be-a-constant.kav](a-number-argument-may-be-a-constant.kav) | A constant worked out while compiling may be a number argument. | runs |
| 2.9 | [a-functions-number-parameter-is-worked-out.kav](a-functions-number-parameter-is-worked-out.kav) | A function's number parameter is worked out from its arguments, and is a constant inside. | runs |
| 2.9 | [a-functions-number-parameter-has-one-value.kav](a-functions-number-parameter-has-one-value.kav) | Arguments that give a number parameter two values are a compile error. | compile error |
| 2.9 | [a-functions-number-parameter-written-at-the-call.kav](a-functions-number-parameter-written-at-the-call.kav) | A number parameter nothing shows is written at the call, with its name. | runs |
| 2.2 | [small-signed-lists-keep-their-sign.kav](small-signed-lists-keep-their-sign.kav) | A list of `Int8` holds negative numbers, which print, compare and sort as numbers. | runs |
| 2.2 | [small-number-lists-keep-every-value.kav](small-number-lists-keep-every-value.kav) | A list of 16- or 32-bit numbers holds every value of its item type, which it gives back, sorts and copies unchanged. | runs |
| 2.2 | [plus-joins-two-lists.kav](plus-joins-two-lists.kav) | `xs + ys` is a new list, the items of `xs` then those of `ys`; neither changes. | runs |
| 2.2 | [plus-equals-adds-to-a-list.kav](plus-equals-adds-to-a-list.kav) | `xs += ys` adds the items of `ys` to the end of `xs`; a copy made before doesn't change. | runs |
| 2.2 | [plus-equals-on-a-const-list-is-an-error.kav](plus-equals-on-a-const-list-is-an-error.kav) | `xs += ys` changes `xs`, so `xs` must be a `let`. | compile error |
| 2.2 | [plus-equals-on-a-field-or-item-leaves-copies.kav](plus-equals-on-a-field-or-item-leaves-copies.kav) | `xs += ys` on a field's or an item's list adds to it; a copy made before doesn't change, and `ys` may be the list itself. | runs |
| 2.2 | [ranges-have-list-methods.kav](ranges-have-list-methods.kav) | A range has the list methods that read it, giving what the list of its numbers would; `to_list()` gives that list. | runs |
| 2.2 | [ranges-of-32-bit-numbers-have-list-methods.kav](ranges-of-32-bit-numbers-have-list-methods.kav) | A range of `Int32` or `UInt32` numbers has a list's methods too, as the list of its numbers in that type. | runs |
| 2.2 | [a-float-key-has-one-place.kav](a-float-key-has-one-place.kav) | Any value can be a key; 0.0 and -0.0 are one key, and NaN equals NaN as a key or set item |
| 2.2 | [a-map-slot-takes-a-value-not-an-optional.kav](a-map-slot-takes-a-value-not-an-optional.kav) | `m[k] = v` takes the map's value type: an optional map read must be unwrapped first. | compile error |
| 2.2 | [enumerate-gives-index-and-item.kav](enumerate-gives-index-and-item.kav) | `xs.enumerate()` gives `(index, item)` pairs, as a value too. | runs |
| 2.3 | [tuples.kav](tuples.kav) | Tuples group values and can be destructured. | runs |
| 2.4 | [record-defaults.kav](record-defaults.kav) | Records are created with named arguments; fields with defaults may be left out. | runs |
| 2.4 | [record-needs-every-field.kav](record-needs-every-field.kav) | A record field without a default must be given. | compile error |
| 2.4 | [record-needs-named-arguments.kav](record-needs-named-arguments.kav) | Records are created with named arguments, not positional ones. | compile error |
| 2.4 | [records-are-values.kav](records-are-values.kav) | Changing a field through a var changes only that variable's value. | runs |
| 2.4 | [lists-of-records-are-values.kav](lists-of-records-are-values.kav) | A list of records holds values: changing a copy, or an item taken out, never changes the original. | runs |
| 2.4 | [a-record-made-in-a-loop-is-new-each-time.kav](a-record-made-in-a-loop-is-new-each-time.kav) | A record made inside a loop holds that pass's field values, so reading one field gives this pass's value. | runs |
| 2.4 | [with-makes-a-copy.kav](with-makes-a-copy.kav) | `with` creates a copy with some fields changed. | runs |
| 2.4 | [record-fields-that-may-be-left-out.kav](record-fields-that-may-be-left-out.kav) | `summary?: String` is short for `summary: String? = none`: a record made or decoded without it holds `none`, and `ask` doesn't require it. | runs |
| 2.4 | [optional-field-takes-one-question-mark.kav](optional-field-takes-one-question-mark.kav) | A field that may be left out takes its `?` once: `summary?: String?` is an error. | compile error |
| 2.4 | [optional-field-has-no-other-default.kav](optional-field-has-no-other-default.kav) | A field that may be left out is `none` when left out, so it takes no other default: `count?: Int = 3` is an error. | compile error |
| 2.4, 2.9 | [generic-fields-take-defaults.kav](generic-fields-take-defaults.kav) | A field whose type uses the record's type parameter can have a default. | runs |
| 2.5 | [extend-adds-methods.kav](extend-adds-methods.kav) | `extend` adds methods to an existing type. | runs |
| 2.5 | [generic-types-are-extended-elsewhere/](generic-types-are-extended-elsewhere/src/main.kav) | `extend<S> Box<S>` adds methods to a generic type from another module, `S` standing for the type's own parameter. | runs |
| 2.5 | [collections-take-added-methods.kav](collections-take-added-methods.kav) | `extend<T> [T]`, `[K: V]`, `Set<T>` and `Ring<T>` add methods for every item type; a range has a list's. | runs |
| 2.5 | [a-lists-added-method-named-clear-changes-nothing.kav](a-lists-added-method-named-clear-changes-nothing.kav) | A method added to lists is a method like any other, whatever its name: `clear` or `insert` on a `const` list gives a value and leaves the list as it was. | runs |
| 2.5 | [collection-extend-names-its-item-types.kav](collection-extend-names-its-item-types.kav) | An extend of a collection names each item type: `extend [Int]` is an error. | compile error |
| 2.5 | [added-methods-keep-built-in-names.kav](added-methods-keep-built-in-names.kav) | A method added to a collection can't take the name of one it has. | compile error |
| 2.5 | [added-methods-keep-grouping-names.kav](added-methods-keep-grouping-names.kav) | A method added to a list can't take the name of a grouping or statistics method (14.2), as it can't take `len`. | compile error |
| 2.5 | [methods.kav](methods.kav) | Methods take self; functions without self are called on the type. | runs |
| 2.9 | [generic-type-methods-know-their-type-arguments.kav](generic-type-methods-know-their-type-arguments.kav) | Inside a generic type's methods, its type parameter is the type the value was made with, so `json.decode<I>` decodes into it. | runs |
| 2.5, 14.2 | [methods-may-share-collection-names.kav](methods-may-share-collection-names.kav) | A type's own `add`, `push` or `remove` is its method, not the built-in one of lists, maps and sets. | runs |
| 2.6 | [variants-are-written-with-their-type.kav](variants-are-written-with-their-type.kav) | A variant is always written with its union's name; a bare name is a compile error. | compile error |
| 2.6 | [variants-named-like-built-in-types.kav](variants-named-like-built-in-types.kav) | A variant may have a built-in type's name: as a value or pattern it means the variant, in a type the built-in type. | runs |
| 2.6 | [variant-fields-have-defaults.kav](variant-fields-have-defaults.kav) | A variant's fields may have defaults, which may be left out. | runs |
| 2.6 | [variant-field-defaults-have-the-field-type.kav](variant-field-defaults-have-the-field-type.kav) | A variant field's default must have the field's type. | compile error |
| 2.6 | [enums-list-name-and-parse.kav](enums-list-name-and-parse.kav) | An enum's `all()`, `name()` and `parse(text)`. | runs |
| 2.6 | [enum-variants-have-numbers.kav](enum-variants-have-numbers.kav) | An enum's variants may have numbers: `value()` and `from(n)`. | runs |
| 2.6 | [enum-numbers-are-all-or-none.kav](enum-numbers-are-all-or-none.kav) | Every variant has a number, or none does. | compile error |
| 2.6 | [enum-helpers-need-an-enum.kav](enum-helpers-need-an-enum.kav) | `all`, `parse` and `from` are for unions whose variants carry no fields. | compile error |
| 2.7 | [no-null.kav](no-null.kav) | There is no null; only an optional type can hold none. | compile error |
| 2.7 | [optional-chaining-and-default.kav](optional-chaining-and-default.kav) | ?. reads through an optional, ?? gives a default, if let unwraps. | runs |
| 2.7 | [a-value-fills-an-optional-inside-a-type.kav](a-value-fills-an-optional-inside-a-type.kav) | A `T` can be used wherever a `T?` is expected, also as a lambda's result and as the value of a `Shared<T?>`. | runs |
| 2.7 | [a-value-fills-an-optional-in-a-dict-or-tuple.kav](a-value-fills-an-optional-in-a-dict-or-tuple.kav) | A `T` fills a `T?` inside a dict or tuple literal written where the dict's or tuple's type is expected. | runs |
| 2.7 | [unwrap-none-panics.kav](unwrap-none-panics.kav) | .unwrap() on none panics. | panic |
| 2.7 | [unwrap-gives-the-value-of-every-kind.kav](unwrap-gives-the-value-of-every-kind.kav) | `.unwrap()`, `is_some()` and `is_none()` work on an optional of every kind of value. | runs |
| 2.7 | [unwrap-outside-tests-warns.kav](unwrap-outside-tests-warns.kav) | `.unwrap()` outside `test` blocks and `example` clauses gets a warning; `?? panic("…")` says why and gets none. | warning |
| 2.7 | [unwrap-in-a-test-does-not-warn.kav](unwrap-in-a-test-does-not-warn.kav) | `.unwrap()` in a `test` block or an `example` clause gets no warning. | test pass |
| 2.7 | [a-function-fits-an-optional-function-type.kav](a-function-fits-an-optional-function-type.kav) | A function fits an optional function type, written in parentheses: `(fn() -> Int)?` takes a named function, a lambda or `none`. | runs |
| 2.7 | [an-optional-function-type-is-shown-in-parentheses.kav](an-optional-function-type-is-shown-in-parentheses.kav) | A message shows an optional function type in parentheses, `(fn() -> Int)?`; `fn() -> Int?` gives an `Int?`. | compile error |
| 2.7 | [optionals-do-not-nest.kav](optionals-do-not-nest.kav) | Optionals don't nest: `?.` to an optional field gives a `T?`, not a `T??`. | runs |
| 2.7 | [a-default-that-may-be-missing-gives-an-optional.kav](a-default-that-may-be-missing-gives-an-optional.kav) | `a ?? b` with an optional `b` gives an optional: the first that holds a value. | runs |
| 2.7 | [question-dot-calls-methods.kav](question-dot-calls-methods.kav) | `?.` calls methods too, giving `none` when the left side is; a `none` branch makes an `if` optional |
| 2.8 | [interfaces-are-explicit.kav](interfaces-are-explicit.kav) | A type implements an interface only when it says so. | compile error |
| 2.8 | [interfaces-need-every-method.kav](interfaces-need-every-method.kav) | A type that says it implements an interface has each of its methods. | compile error |
| 2.8, 3.9 | [interface-methods-keep-inout.kav](interface-methods-keep-inout.kav) | An implementing method marks the same parameters `inout`. | compile error |
| 2.8 | [interface-methods-keep-types.kav](interface-methods-keep-types.kav) | An implementing method has the interface's types, with its type arguments put in. | compile error |
| 2.8 | [interfaces.kav](interfaces.kav) | A type implements an interface with `type T: I` or `extend T: I`. | runs |
| 2.8 | [built-in-types-implement-with-extend.kav](built-in-types-implement-with-extend.kav) | `extend` makes a built-in type implement an interface, so it meets that bound. | runs |
| 2.8, 2.9 | [interface-bounds-check-built-in-types.kav](interface-bounds-check-built-in-types.kav) | A built-in type meets an interface bound only when an `extend` says it implements the interface. | compile error |
| 2.9 | [generics.kav](generics.kav) | Functions and types can be generic. | runs |
| 2.9, 2.5 | [methods-have-type-parameters.kav](methods-have-type-parameters.kav) | A method may have type parameters of its own, like a function, and each call fills them in. | runs |
| 2.9, 3.3 | [lambdas-keep-type-parameters.kav](lambdas-keep-type-parameters.kav) | A lambda made inside a generic function keeps that call's type arguments wherever it is called later. | runs |
| 2.9, 2.12 | [generic-methods-know-their-type-arguments.kav](generic-methods-know-their-type-arguments.kav) | A generic method runs with the type arguments of its call, written or inferred, as a generic function does. | runs |
| 2.9, 3.4 | [type-arguments-come-through-function-arguments.kav](type-arguments-come-through-function-arguments.kav) | A type parameter shown only by a function-typed argument is found from that function's type. | runs |
| 2.9 | [generic-types-have-methods.kav](generic-types-have-methods.kav) | Methods of a generic type work for every type argument. | runs |
| 2.9 | [number-bounds-do-arithmetic.kav](number-bounds-do-arithmetic.kav) | `T: Number` and `T: Floating` let generic code do arithmetic, use literals and `T(x)`, and call `std.math` on `T`; each type it is used with gets its own copy. | runs |
| 2.9 | [a-number-bound-takes-only-numbers.kav](a-number-bound-takes-only-numbers.kav) | A type given for a parameter with a number bound must be a number type; for `Floating`, `Float` or `Float32`. | compile error |
| 2.9 | [a-fraction-needs-floating.kav](a-fraction-needs-floating.kav) | A literal with a fraction is a `T` only when `T` is `Floating`. | compile error |
| 2.9 | [a-method-can-add-a-bound.kav](a-method-can-add-a-bound.kav) | A method may add a bound to its type's parameter with `where`; a bare literal becomes a `Float` there. | runs |
| 2.9 | [a-method-bound-must-be-met.kav](a-method-bound-must-be-met.kav) | Calling a method whose `where` bound isn't met is a compile error. | compile error |
| 2.10 | [parameter-types-required.kav](parameter-types-required.kav) | Function parameters must have written types. | compile error |
| 2.11 | [secret-cannot-be-printed.kav](secret-cannot-be-printed.kav) | A secret value must not flow into print. | compile error |
| 2.12 | [json-reads-never-panic.kav](json-reads-never-panic.kav) | Reading a `Json` never panics: a missing key or index gives `Null`, and the methods give `none` when the value has another kind. | runs |
| 2.12 | [json-writes-bytes-as-base64.kav](json-writes-bytes-as-base64.kav) | `Bytes` in JSON are base64 text: written standard and padded, read in either alphabet, padded or not, bare or in a field; other text expects "base64 text"; the schema says so. | runs |
| 2.12 | [json-reads-find-each-objects-own-field.kav](json-reads-find-each-objects-own-field.kav) | `j["key"]` gives each object's own field, wherever the key is in the object and whatever made it, or `Null` when it has none. | runs |
| 2.12 | [json-parsed-values-act-like-made-ones.kav](json-parsed-values-act-like-made-ones.kav) | A `Json` from `json.parse` reads, matches, compares, prints and writes exactly like the same value made in the program. | runs |
| 2.12 | [json-literals-build-values.kav](json-literals-build-values.kav) | Where a `Json` is expected, literals become `Json` values, and values inside them are encoded. | runs |
| 2.12 | [json-parse-and-stringify.kav](json-parse-and-stringify.kav) | `json.parse` reads JSON text into a `Json`; `json.stringify` writes it back, compact or indented. | runs |
| 2.12 | [json-decode-in-generic-functions.kav](json-decode-in-generic-functions.kav) | Inside a generic function, `json.decode<T>` decodes into the type its call gave `T`, written or inferred. | runs |
| 2.12 | [json-dates-are-iso-text.kav](json-dates-are-iso-text.kav) | `std.time`'s `Date`, `Time` and `DateTime` are ISO 8601 text in JSON, a `DateTime` in UTC; offsets are turned to UTC, anything else is a problem. | runs |
| 2.12 | [json-schema-describes-types.kav](json-schema-describes-types.kav) | `json.schema<T>()` gives the JSON Schema of `T`, fields in declared order, also for a generic function's type argument. | runs |
| 2.12 | [anonymous-records-have-a-json-schema.kav](anonymous-records-have-a-json-schema.kav) | an anonymous record's JSON Schema is an object like a record's, its fields in the order of their names, an optional one not required. | runs |
| 2.12 | [json-schema-carries-doc-comments.kav](json-schema-carries-doc-comments.kav) | A type's doc comment becomes its schema's `"description"`, and so does a field's, for records and unions alike; a field whose type has one too gets one description, the field's first. | runs |
| 2.12 | [json-limits-stop-hostile-text.kav](json-limits-stop-hostile-text.kav) | Parsing stops with an error, not a crash, on text nested too deep, keys given twice and bad syntax; a huge number is read by its digits. | runs |
| 2.12 | [json-numbers-keep-their-digits.kav](json-numbers-keep-their-digits.kav) | A JSON number keeps its digits: big integers and exact decimals survive parsing, decoding and writing. | runs |
| 2.12 | [json-stringify-writes-every-kind-of-value.kav](json-stringify-writes-every-kind-of-value.kav) | `json.stringify` writes every kind of value, compact or indented, as the same text in the interpreter and native code. | runs |
| 2.12 | [json-comments-only-when-asked.kav](json-comments-only-when-asked.kav) | `json.parse(text, comments: true)` takes comments and trailing commas; plain `json.parse` refuses them. | runs |
| 2.12 | [json-of-encodes-typed-values.kav](json-of-encodes-typed-values.kav) | `json.of` encodes records as objects, unions by variant name, optionals as `null`, and maps with text keys as objects. | runs |
| 2.12 | [json-of-an-empty-list.kav](json-of-an-empty-list.kav) | `json.of([])` encodes an empty list literal as `[]`. | runs |
| 2.12 | [json-of-a-dict-of-json-values.kav](json-of-a-dict-of-json-values.kav) | `json.of` of a dict of `Json` values keeps its fields in order, nested values and all; changing the dict after changes nothing in the `Json`. | runs |
| 2.12, 2.11 | [json-secret-fields-are-written-hidden.kav](json-secret-fields-are-written-hidden.kav) | A `secret` field is written as `"<secret>"`, as `print` shows it. | runs |
| 2.12 | [json-decode-into-records.kav](json-decode-into-records.kav) | `json.decode<T>` reads JSON straight into a typed value: missing fields take their default or `none`, and unions are read by variant name. | runs |
| 2.12 | [json-decode-problems-say-where.kav](json-decode-problems-say-where.kav) | When JSON doesn't fit the type, decoding fails with `Invalid`, whose problems say where and what was expected; numbers must fit their type. | runs |
| 2.12 | [json-decode-lists-every-problem.kav](json-decode-lists-every-problem.kav) | Decoding goes on after a problem, so `Invalid` lists every problem in the document, in its order. | runs |
| 2.12 | [json-decode-problems-in-list-items.kav](json-decode-problems-in-list-items.kav) | A list item that doesn't fit is a problem at its index, also in a list of records stored flat. | runs |
| 2.12 | [json-decode-refuses-unknown-fields.kav](json-decode-refuses-unknown-fields.kav) | Decoding refuses a field the type doesn't have, at its path; `unknown: JsonUnknown.Ignore` skips them. | runs |
| 2.12, 7.3 | [json-decode-checks-invariants.kav](json-decode-checks-invariants.kav) | A decoded value is checked against its types' invariants; a broken one is a problem with the record's path, not a panic. | runs |
| 2.12 | [json-decode-keeps-json-fields.kav](json-decode-keeps-json-fields.kav) | Decoding reads a field of type `Json` as written, whatever it holds. | runs |
| 1.6 | [a-keyword-cant-name-a-field.kav](a-keyword-cant-name-a-field.kav) | A keyword can't name a field, which could never be read. | compile error |
| 2.12, 2.6 | [variants-named-like-jsons-are-written-with-their-type.kav](variants-named-like-jsons-are-written-with-their-type.kav) | A program's variant named like one of `Json`'s: each is written with its own union's name. | runs |
| 2.14 | [anonymous-records-need-no-type.kav](anonymous-records-need-no-type.kav) | A record value or type is written inline with no declaration; matching is structural, and `type X = (…)` aliases the shape. | runs |
| 2.14, 2.7 | [anonymous-record-fields-take-optionals.kav](anonymous-record-fields-take-optionals.kav) | Where an anonymous record of known fields is expected, a `T` fills a `T?` field. | runs |
| 2.15 | [interface-values-dispatch-at-run-time.kav](interface-values-dispatch-at-run-time.kav) | An interface is also a value type: any implementing type fits, and method calls dispatch at run time. | runs |
| 2.15 | [interface-methods-can-fail.kav](interface-methods-can-fail.kav) | A method that can fail fails the same way through an interface value, with `try` or `catch`. | runs |
| 2.15 | [generic-interface-values.kav](generic-interface-values.kav) | A generic interface is a value type with its type arguments; its methods give and take them. | runs |
| 2.15 | [generic-interface-arguments-must-match.kav](generic-interface-arguments-must-match.kav) | A type implementing `Getter<String>` doesn't fit a `Getter<Int>`. | compile error |
| 2.15 | [generic-types-as-interface-values.kav](generic-types-as-interface-values.kav) | A value of a generic type fits an interface it implements, whatever its type arguments. | runs |
| 2.15 | [built-in-types-as-interface-values.kav](built-in-types-as-interface-values.kav) | A built-in type that implements an interface fits an interface value, a number literal too. | runs |
| 2.12 | [json-describe-describes-a-function.kav](json-describe-describes-a-function.kav) | `json.describe(f)` gives a function's name, doc comment, parameters, result and error schemas, capabilities and examples. | runs |
| 2.12 | [json-describe-takes-function-values.kav](json-describe-takes-function-values.kav) | `json.describe(value)` on a function value gives `FnSchema?`: a named function's description, `none` for a lambda. | runs |
| 2.12 | [generic-records-have-a-json-schema.kav](generic-records-have-a-json-schema.kav) | A generic record's instance has a JSON Schema, with its type arguments in its fields' places. | runs |
| 2.18 | [text-views-read-without-copying.kav](text-views-read-without-copying.kav) | `s.view()` and a slice of it, `s.view()[start:end]`, give a `StrView`, whose `trim`, `split` and `lines` give views too; a view compares and orders by its text, with views and `String`s, and converts as text does. | runs |
| 2.18 | [text-builders-change-in-place.kav](text-builders-change-in-place.kav) | A `TextBuilder` changes in place at clamped character positions; a view or copy of it keeps the text it had. | runs |
| 2.18 | [text-builder-start-after-end-panics.kav](text-builder-start-after-end-panics.kav) | A builder's `remove` or `replace` from a start after its end is a panic. | panic |
| 2.18 | [text-builder-changes-need-let.kav](text-builder-changes-need-let.kav) | Changing a builder held by a `const` is an error. | compile error |
| 2.12, 1.8 | [json-objects-are-equal-whatever-the-key-order.kav](json-objects-are-equal-whatever-the-key-order.kav) | Two `Json` values are equal when they are the same variant with equal contents; objects compare like maps, so key order doesn't count, but array order does. | runs |
| 2.9 | [a-type-argument-nothing-fills-is-an-error.kav](a-type-argument-nothing-fills-is-an-error.kav) | A type argument no field holds and nothing else fixes must be written: `Box(raw: text)` alone is a compile error. | compile error |
| 2.9 | [a-type-argument-nothing-says-is-written-at-the-call.kav](a-type-argument-nothing-says-is-written-at-the-call.kav) | A generic function's type argument that nothing works out must be written at the call: `print(zero())` is a compile error. | compile error |
| 2.9 | [a-generic-type-in-a-signature-has-its-arguments.kav](a-generic-type-in-a-signature-has-its-arguments.kav) | A generic type in a signature is written with its type arguments: `fn launder(p: Pair)` is a compile error. | compile error |
| 1.11 | [a-type-implements-display.kav](a-type-implements-display.kav) | A type may implement the prelude's `Display` interface, even in a program that uses `std.system`, whose screen type has its own name. | runs |
| 14.2 | [bigint-has-abs-min-max-and-clamp.kav](bigint-has-abs-min-max-and-clamp.kav) | `abs`, `min`, `max` and `clamp` work on `BigInt` as on the other whole numbers. | runs |
| 1.11 | [floats-print-with-a-point-or-an-exponent.kav](floats-print-with-a-point-or-an-exponent.kav) | a `Float` prints in the shortest form that reads back exactly, always with a `.` or an exponent, from the smallest to the largest. | runs |
| 2.2 | [a-key-set-again-keeps-its-place.kav](a-key-set-again-keeps-its-place.kav) | Maps and sets keep the order in which items were first added: setting a key again, or adding a value again, does not move it. | runs |
| 2.2 | [a-map-key-has-the-maps-key-type.kav](a-map-key-has-the-maps-key-type.kav) | A map is read and set with keys of its own key type; a key of another type is a compile error. | compile error |
| 2.2 | [a-map-read-is-an-optional.kav](a-map-read-is-an-optional.kav) | Reading a map with `ages[key]` gives an optional (`Int?`), never a plain value, even for a key that is there. | compile error |
| 2.2 | [a-negative-index-panics.kav](a-negative-index-panics.kav) | `items[i]` panics for an index outside the list; a negative index is outside it, not counted from the end. | panic |
| 2.2 | [a-range-has-no-push.kav](a-range-has-no-push.kav) | Methods that change a list (`push`, `pop`) are not a range's. | compile error |
| 2.2 | [copies-of-maps-and-sets-keep-their-items.kav](copies-of-maps-and-sets-keep-their-items.kav) | A copy of a map or set is a value of its own: changing one, or a collection held inside it, leaves the other as it was. | runs |
| 2.2 | [list-first-last-and-get-of-nothing-are-none.kav](list-first-last-and-get-of-nothing-are-none.kav) | `first`, `last` and `get` give an optional: `none` for an empty list, and `get` gives `none` for any index outside the list, below 0 too. | runs |
| 2.2 | [list-items-share-one-type.kav](list-items-share-one-type.kav) | The items of a list have one type: items of different kinds need a union, so a list literal that mixes them is a compile error. | compile error |
| 2.2 | [list-plus-needs-the-same-item-type.kav](list-plus-needs-the-same-item-type.kav) | `xs + ys` joins two lists of the same type; lists of different item types are a compile error. | compile error |
| 2.2 | [list-reading-methods-on-empty-and-full-lists.kav](list-reading-methods-on-empty-and-full-lists.kav) | `filter`, `map`, `flat_map`, `any`, `all`, `contains` and `enumerate` read a list without changing it; an empty list gives an empty list, `any` false and `all` true. | runs |
| 2.2 | [map-methods-read-keys-and-values.kav](map-methods-read-keys-and-values.kav) | A map has `len`, `is_empty`, `get`, `contains_key`, `keys`, `values` and `remove`; a missing key gives `none`, keys and values come in insertion order, and removing a missing key changes nothing. | runs |
| 2.2 | [nested-collections-change-in-place.kav](nested-collections-change-in-place.kav) | An item of an item can be changed in place (`grid[0][1] = v`, `grid[1].push(v)`) in a `let`; a copy made before keeps its items. | runs |
| 2.2 | [ranges-at-the-edges.kav](ranges-at-the-edges.kav) | A range reads as the list of its numbers: `a..b` with `b` at or below `a` is empty, `a..=a` holds `a` alone, and `first`, `last` and `get` read it as that list. | runs |
| 2.2 | [a-range-in-a-variable-reads-as-its-numbers.kav](a-range-in-a-variable-reads-as-its-numbers.kav) | A variable, a list or a lambda's parameter can hold a range, and a `for` and the list methods read it as the same range written in place. | runs |
| 2.2 | [a-range-prints-its-end-left-out.kav](a-range-prints-its-end-left-out.kav) | A range held in a value prints as its start and its end left out, so `0..=4` prints `0..5`. | runs |
| 2.2 | [ranges-are-equal-by-start-and-end-left-out.kav](ranges-are-equal-by-start-and-end-left-out.kav) | Two ranges are equal when their starts are equal and their ends, counted as left out, are equal: `0..=4 == 0..5`. | runs |
| 2.2 | [a-range-type-is-written-range-of-its-numbers.kav](a-range-type-is-written-range-of-its-numbers.kav) | A range's type is written `Range<T>`, so a parameter, a result, a field, a list's item and a dict's value can be a range, and `0..n` goes in as written. | runs |
| 2.2 | [a-range-of-floats-is-not-a-type.kav](a-range-of-floats-is-not-a-type.kav) | A range counts whole numbers, so `Range<Float>` is a compile error. | compile error |
| 2.2, 2.12 | [json-of-a-range-is-its-printed-form.kav](json-of-a-range-is-its-printed-form.kav) | A range is written to JSON as its printed form, `"0..5"`, one way only. | runs |
| 2.2, 2.12 | [json-decode-of-a-range-is-a-compile-error.kav](json-decode-of-a-range-is-a-compile-error.kav) | `json.decode` of a type that holds a range is a compile error. | compile error |
| 2.2 | [remove-from-a-const-map-is-an-error.kav](remove-from-a-const-map-is-an-error.kav) | `remove` changes the map it is called on, so it needs a `let`. | compile error |
| 2.2 | [removing-a-key-keeps-the-order-of-the-rest.kav](removing-a-key-keeps-the-order-of-the-rest.kav) | Removing from a map or set leaves the other items in the order they were added, in large ones too. | runs |
| 2.2 | [setting-a-key-of-a-const-map-is-an-error.kav](setting-a-key-of-a-const-map-is-an-error.kav) | `ages[name] = v` changes the map, so like assignment it needs a `let`. | compile error |
| 2.2 | [setting-an-item-of-a-const-list-is-an-error.kav](setting-an-item-of-a-const-list-is-an-error.kav) | `items[i] = v` changes the list, so like assignment it needs a `let`. | compile error |
| 2.2 | [setting-an-item-past-the-end-panics.kav](setting-an-item-past-the-end-panics.kav) | `items[i] = v` changes an item that is there; an index at or past the end panics, it never adds an item. | panic |
| 2.3 | [a-tuple-has-no-item-past-its-size.kav](a-tuple-has-no-item-past-its-size.kav) | A tuple's size is fixed by its type: reading an item past it is a compile error. | compile error |
| 2.3 | [tuple-destructuring-needs-every-item.kav](tuple-destructuring-needs-every-item.kav) | A tuple is taken apart by position, one name for each item: a pattern with more names than the tuple has items is a compile error. | compile error |
| 2.3 | [tuple-items-are-read-by-position.kav](tuple-items-are-read-by-position.kav) | A tuple's items are read by position, `t.0`, `t.1`, …, each with its own type; tuples are values compared by `==` item by item. | runs |
| 2.3 | [tuple-items-must-have-their-types.kav](tuple-items-must-have-their-types.kav) | Each item of a tuple has its own type: a tuple whose item has another type is a compile error. | compile error |
| 2.4, 1.4 | [field-of-a-const-record-cannot-change.kav](field-of-a-const-record-cannot-change.kav) | Fields are assigned only through a `let`: assigning a field of a `const` record is an error. | compile error |
| 2.4 | [optional-typed-field-must-still-be-given.kav](optional-typed-field-must-still-be-given.kav) | A field written `nickname: String?` (no `?` after the name, no default) must still be given, perhaps as `none`. | compile error |
| 2.4 | [record-default-has-the-field-type.kav](record-default-has-the-field-type.kav) | A record field's default must have the field's type. | compile error |
| 2.4 | [record-defaults-are-fresh-for-each-value.kav](record-defaults-are-fresh-for-each-value.kav) | Records are values: a default is made afresh for each record, and a copy from `with` or a function call never shares its lists or maps. | runs |
| 2.4 | [record-field-must-have-its-type.kav](record-field-must-have-its-type.kav) | Each named argument of a record must have its field's type. | compile error |
| 2.4 | [record-refuses-an-unknown-field.kav](record-refuses-an-unknown-field.kav) | A record is made only from its own fields: a named argument the type has no field for is an error. | compile error |
| 2.4 | [records-are-copied-into-calls-and-fields.kav](records-are-copied-into-calls-and-fields.kav) | Records are values: a record passed to a function, or stored in another record, is a copy, so changing it never changes the original. | runs |
| 2.4 | [with-names-only-existing-fields.kav](with-names-only-existing-fields.kav) | `with` changes fields the record has: naming a field it doesn't have is an error. | compile error |
| 2.5 | [extend-adds-methods-to-a-union.kav](extend-adds-methods-to-a-union.kav) | `extend` adds methods to a union, and they work on every variant. | runs |
| 2.5 | [extend-names-only-the-types-parameters.kav](extend-names-only-the-types-parameters.kav) | The names after `extend<…>` stand for the type's own parameters: a name that isn't one of them is an error. | compile error |
| 2.6 | [a-types-own-enum-helper-is-used.kav](a-types-own-enum-helper-is-used.kav) | A function or method an enum declares itself with a helper's name (`all`, `name`, `parse`, `value`, `from`) is used instead of the built-in one. | runs |
| 2.6 | [enum-numbers-are-unique.kav](enum-numbers-are-unique.kav) | No two variants of an enum have the same number. | compile error |
| 2.6 | [match-must-cover-variants-with-fields.kav](match-must-cover-variants-with-fields.kav) | A `match` on a union must cover every variant, those that carry fields too. | compile error |
| 2.6 | [variant-needs-its-fields.kav](variant-needs-its-fields.kav) | A variant field without a default must be given, as a record field must. | compile error |
| 2.7 | [a-field-of-an-optional-is-read-with-question-dot.kav](a-field-of-an-optional-is-read-with-question-dot.kav) | A field of a `T?` is read with `?.` or after unwrapping it: `.` on an optional is an error. | compile error |
| 2.7 | [an-optional-is-not-a-plain-value.kav](an-optional-is-not-a-plain-value.kav) | A `T?` is not a `T`: passing an optional where a plain value is expected is an error; handle `none` first. | compile error |
| 2.7 | [match-with-a-none-arm-is-optional.kav](match-with-a-none-arm-is-optional.kav) | A `match` whose one arm is `none` and the others a `T` gives a `T?`. | runs |
| 2.7 | [question-dot-skips-arguments-when-none.kav](question-dot-skips-arguments-when-none.kav) | `x?.m(a)` works out its arguments only when `x` is not `none`. | runs |
| 2.8 | [interface-methods-fail-as-declared.kav](interface-methods-fail-as-declared.kav) | A method that implements an interface's method can fail exactly when the interface's can: one that fails where the interface's can't is an error. | compile error |
| 2.8 | [interface-methods-take-as-many-values.kav](interface-methods-take-as-many-values.kav) | A method that implements an interface's method takes as many values as the interface's. | compile error |
| 2.8 | [interface-self-is-the-implementing-type.kav](interface-self-is-the-implementing-type.kav) | `Self` in an interface's method is read as the implementing type. | runs |
| 2.8 | [interface-methods-list-their-uses.kav](interface-methods-list-their-uses.kav) | An interface method lists its capabilities with `uses`; an implementation may use them, and a caller through the interface needs them. | runs |
| 2.8 | [implementations-use-only-what-the-interface-lists.kav](implementations-use-only-what-the-interface-lists.kav) | A method that implements an interface's method may use only the capabilities the interface's method lists. | compile error |
| 2.8 | [interface-calls-need-what-the-method-lists.kav](interface-calls-need-what-the-method-lists.kav) | Calling a method through an interface value needs what the interface's method lists. | compile error |
| 2.8, 2.9 | [bounded-calls-need-what-the-method-lists.kav](bounded-calls-need-what-the-method-lists.kav) | Calling a method through a generic bound `T: I` needs what the interface's method lists. | compile error |
| 2.9 | [a-generic-type-takes-its-number-of-type-arguments.kav](a-generic-type-takes-its-number-of-type-arguments.kav) | A generic type is written with as many type arguments as it has parameters. | compile error |
| 2.9 | [a-generic-types-bound-must-be-met.kav](a-generic-types-bound-must-be-met.kav) | A generic type's bound must be met by the type it is made with: a record that doesn't implement `Comparable` can't fill `T: Comparable`. | compile error |
| 2.9 | [a-generic-types-interface-bound-must-be-met.kav](a-generic-types-interface-bound-must-be-met.kav) | A generic type's interface bound must be met by the type it is made with: `Int` doesn't implement `Describe`, so it can't fill `T: Describe`. | compile error |
| 2.9, 2.10 | [a-written-generic-type-meets-its-interface-bound.kav](a-written-generic-type-meets-its-interface-bound.kav) | A generic type written with its arguments must meet its interface bounds, in a signature as anywhere. | compile error |
| 2.9 | [a-written-type-meets-its-number-bound.kav](a-written-type-meets-its-number-bound.kav) | A generic type's number bound holds wherever the type is written: in a signature, a field's type or a variable's type, and for a type parameter given there. | compile error |
| 2.9 | [a-type-parameter-given-to-a-bounded-type-needs-the-bound.kav](a-type-parameter-given-to-a-bounded-type-needs-the-bound.kav) | A type parameter given to a generic type with an interface bound must have that bound itself. | compile error |
| 2.9 | [a-generic-types-interface-bound-can-be-used.kav](a-generic-types-interface-bound-can-be-used.kav) | Inside a generic type, a type parameter with an interface bound has that interface's methods. | runs |
| 2.9 | [a-generic-call-whose-types-grow-is-an-error.kav](a-generic-call-whose-types-grow-is-an-error.kav) | A generic function that calls itself with a type made from its own type parameter, as `[T]` for `T`, is a compile error: its copies would never end. | compile error |
| 2.9 | [generic-calls-that-grow-through-each-other-are-an-error.kav](generic-calls-that-grow-through-each-other-are-an-error.kav) | Generic functions that call each other in a circle are a compile error when a call on the circle gives a type made from a type parameter. | compile error |
| 2.9 | [generic-calls-whose-types-dont-grow-run.kav](generic-calls-whose-types-dont-grow-run.kav) | A generic function may call itself, directly or through others, with its own type parameters, in any order, or with types written out. | runs |
| 2.9 | [a-number-bound-is-floating-not-float.kav](a-number-bound-is-floating-not-float.kav) | A bound is an interface: `Float` is a type, so `<T: Float>` is an error, and the bound for floating-point numbers is `Floating`. | compile error |
| 2.9 | [a-where-bound-is-a-number-bound.kav](a-where-bound-is-a-number-bound.kav) | A method's `where` bound is `Number`, `Floating` or an operator's interface; another interface there is an error. | compile error |
| 2.9 | [one-type-parameter-is-one-type.kav](one-type-parameter-is-one-type.kav) | Every use of a type parameter in one call is the same type: `same(1, "one")` finds no `T`. | compile error |
| 2.9 | [a-type-parameter-is-not-a-value.kav](a-type-parameter-is-not-a-value.kav) | A type parameter names a type, not a value: using it as a value is a compile error. | compile error |
| 2.9 | [an-interface-bound-is-met-by-a-type-parameters-bounds.kav](an-interface-bound-is-met-by-a-type-parameters-bounds.kav) | A type parameter meets an interface bound only when its own bounds include that interface. | compile error |
| 2.9 | [an-interface-bound-is-checked-once-the-type-is-known.kav](an-interface-bound-is-checked-once-the-type-is-known.kav) | An interface bound on a type not known yet is checked once it is known: a lambda's parameter that turns out an `Int` doesn't meet `Describe`. | compile error |
| 2.9 | [where-is-a-name-elsewhere.kav](where-is-a-name-elsewhere.kav) | `where` is a keyword only after a method's result type: elsewhere it may be a name. | runs |
| 2.9 | [whole-number-overflow-panics-in-generic-code.kav](whole-number-overflow-panics-in-generic-code.kav) | Whole-number overflow panics in generic code as it does elsewhere. | panic |
| 2.10, 3.1 | [a-value-return-needs-an-arrow.kav](a-value-return-needs-an-arrow.kav) | A function that returns a value must write its return type; with no `->` it returns nothing. | compile error |
| 2.10 | [lambda-and-local-types-are-inferred.kav](lambda-and-local-types-are-inferred.kav) | Local variables and lambda parameters and results need no written types: they are inferred. | runs |
| 2.10 | [record-field-types-required.kav](record-field-types-required.kav) | Record fields must have written types. | compile error |
| 2.11, 8.7 | [secret-cannot-be-debugged.kav](secret-cannot-be-debugged.kav) | A secret value must not flow into `debug`. | compile error |
| 2.11, 8.7 | [secret-cannot-go-into-a-panic.kav](secret-cannot-go-into-a-panic.kav) | A secret value must not flow into an error message: `panic(secret)` is an error. | compile error |
| 2.11, 8.7 | [secret-cannot-go-into-an-error-value.kav](secret-cannot-go-into-an-error-value.kav) | A secret value must not flow into an error's field unless that field is itself `secret`. | compile error |
| 2.11, 1.11 | [secret-fields-print-as-secret.kav](secret-fields-print-as-secret.kav) | Printing a record shows a secret field as `<secret>`, never its value. | runs |
| 2.12 | [json-bad-escapes-and-control-characters-are-errors.kav](json-bad-escapes-and-control-characters-are-errors.kav) | In JSON text, invalid escapes, raw control characters and unpaired surrogates are syntax errors. | runs |
| 2.12 | [json-char-is-text-of-one-character.kav](json-char-is-text-of-one-character.kav) | A `Char` is written as text of one character, and decoding takes only text of one character. | runs |
| 2.12 | [json-decode-reads-maps-with-text-keys.kav](json-decode-reads-maps-with-text-keys.kav) | A map with `String` keys decodes from an object, keeping its keys in order, bare or as a field. | runs |
| 2.12 | [json-decode-refuses-a-key-given-twice.kav](json-decode-refuses-a-key-given-twice.kav) | A key that appears twice in one object is an error when decoding too, at any depth, with where it is. | runs |
| 2.12 | [json-decode-refuses-an-unknown-variant.kav](json-decode-refuses-an-unknown-variant.kav) | A union is read by variant name; a name the union doesn't have, or a variant with fields given without them, is a problem at its path. | runs |
| 2.12 | [json-decode-text-booleans-arrays-and-objects-must-match.kav](json-decode-text-booleans-arrays-and-objects-must-match.kav) | Decoding is strict about values: text, booleans, arrays and objects must match the field's type, and `null` fits only an optional, which it makes `none`. | runs |
| 2.12 | [json-describe-refuses-a-parameter-with-no-schema.kav](json-describe-refuses-a-parameter-with-no-schema.kav) | `json.describe(f)` of a named function whose parameter type has no schema (a map with other keys) is a compile error. | compile error |
| 2.12 | [json-huge-exponents-are-out-of-range.kav](json-huge-exponents-are-out-of-range.kav) | A number whose exponent puts it beyond 10^10_000, or below 10^-10_000, is out of range: `decimal()` gives `none`, and a `Decimal` field refuses it. | runs |
| 2.12 | [json-infinities-are-written-as-null.kav](json-infinities-are-written-as-null.kav) | `NaN` and the infinities are written as `null`, as JavaScript does, bare, in lists and in record fields. | runs |
| 2.12 | [json-int-and-bigint-read-only-whole-numbers.kav](json-int-and-bigint-read-only-whole-numbers.kav) | `int()` reads a `Number` written without a fraction or exponent that fits `Int`, and `bigint()` one of any size; any other number gives `none`. | runs |
| 2.12 | [json-len-counts-only-arrays-and-objects.kav](json-len-counts-only-arrays-and-objects.kav) | `len()` gives the items of an `Array` or the fields of an `Object`, and 0 for every other kind, text included. | runs |
| 2.12 | [json-limits-can-be-raised-up-to-a-cap.kav](json-limits-can-be-raised-up-to-a-cap.kav) | A call can raise `max_depth` above 128, but never past 10_000; decoding has the same limits. | runs |
| 2.12 | [json-limits-on-size-and-fields.kav](json-limits-on-size-and-fields.kav) | Text longer than `max_bytes`, or an object with more than `max_fields` fields, is an error, not a value; text within the limits reads. | runs |
| 2.12 | [json-literals-encode-typed-values-inside.kav](json-literals-encode-typed-values-inside.kav) | Inside a `Json` literal, any expression whose type can be encoded is converted, at any depth: records, unions, optionals and lists of them. | runs |
| 2.12, 2.11 | [json-literals-hide-secret-fields.kav](json-literals-hide-secret-fields.kav) | A value inside a `Json` literal is written as `json.of` writes it: a `secret` field there is `"<secret>"`. | runs |
| 2.12 | [json-nan-infinity-and-hex-are-refused-even-in-jsonc.kav](json-nan-infinity-and-hex-are-refused-even-in-jsonc.kav) | `NaN`, `Infinity`, hex numbers and the rest of JSON5 are syntax errors, even with `comments: true`. | runs |
| 2.12 | [json-of-a-function-is-its-printed-form.kav](json-of-a-function-is-its-printed-form.kav) | A function is written as its printed form, `"<function>"`, one way only. | runs |
| 2.12 | [json-decode-of-a-function-is-a-compile-error.kav](json-decode-of-a-function-is-a-compile-error.kav) | `json.decode` of a type holding a function is a compile error. | compile error |
| 2.12 | [json-keys-are-written-as-text.kav](json-keys-are-written-as-text.kav) | Dict keys are JSON text: numbers, `Bool` and variants as their text, other keys as compact JSON; decoding reads each back. | runs |
| 2.12 | [json-big-as-text-writes-bigint-and-decimal-as-text.kav](json-big-as-text-writes-bigint-and-decimal-as-text.kav) | `big_as_text: true` writes `BigInt` and `Decimal` as text; decoding and `.bigint()` read both forms. | runs |
| 2.12 | [json-parse-refuses-text-that-is-not-standard-json.kav](json-parse-refuses-text-that-is-not-standard-json.kav) | `json.parse` takes only standard JSON (RFC 8259): anything else is a `Syntax` error, never a value. | runs |
| 2.12 | [json-schema-of-a-map-with-other-keys-is-a-compile-error.kav](json-schema-of-a-map-with-other-keys-is-a-compile-error.kav) | A map with keys other than `String` has no schema: `json.schema<T>()` of a record holding one is a compile error. | compile error |
| 2.12 | [json-schema-of-a-tuple-is-a-compile-error.kav](json-schema-of-a-tuple-is-a-compile-error.kav) | A type with no schema, such as a tuple, is a compile error for `json.schema<T>()`. | compile error |
| 2.12 | [json-schema-of-maps-and-numbers.kav](json-schema-of-maps-and-numbers.kav) | In a schema, a map with `String` keys is an object with `additionalProperties`, sized integers are `integer` (unsigned ones with `"minimum": 0`), `Float` and `Decimal` are `number`, and `Bool` is `boolean`. | runs |
| 2.12 | [json-schema-of-a-json-value-is-any-value.kav](json-schema-of-a-json-value-is-any-value.kav) | In a schema, a `Json` value is `{}`, which allows any JSON value, also as a record's field. | runs |
| 2.12 | [json-schema-of-a-type-that-holds-itself-is-a-compile-error.kav](json-schema-of-a-type-that-holds-itself-is-a-compile-error.kav) | A record or union that holds itself has no JSON Schema: `json.schema<T>()` of it is a compile error. | compile error |
| 2.12, 2.11 | [json-stringify-hides-secret-fields-in-lists.kav](json-stringify-hides-secret-fields-in-lists.kav) | `json.stringify` of a list of records with a `secret` field writes each as `"<secret>"`, through generic code too. | runs |
| 2.12 | [json-text-escapes-are-read.kav](json-text-escapes-are-read.kav) | `json.parse` reads every JSON escape in text, a surrogate pair as one character, and `json.stringify` writes text that reads back the same. | runs |
| 2.12 | [json-values-of-every-kind-round-trip.kav](json-values-of-every-kind-round-trip.kav) | Decoding is the reverse of encoding: records, unions, optionals, lists, maps, sets, sized numbers, `Char`, `Decimal`, `BigInt` and nesting come back equal. | runs |
| 2.12 | [json-whole-number-fields-refuse-fractions-and-overflow.kav](json-whole-number-fields-refuse-fractions-and-overflow.kav) | An integer field takes only a number written without a fraction or exponent that fits its type; anything else is a problem naming the type, while a `Float` field takes any number. | runs |
| 2.14 | [anonymous-record-fields-change-through-let.kav](anonymous-record-fields-change-through-let.kav) | An anonymous record's fields are assigned through a `let`, like any record's, and a copy made before keeps its value. | runs |
| 2.14 | [anonymous-record-fields-must-have-their-types.kav](anonymous-record-fields-must-have-their-types.kav) | Anonymous record types match only with the same field types. | compile error |
| 2.14, 1.4 | [anonymous-record-fields-of-a-const-cannot-change.kav](anonymous-record-fields-of-a-const-cannot-change.kav) | An anonymous record's field can't be assigned through a `const`. | compile error |
| 2.14 | [anonymous-records-match-by-field-names.kav](anonymous-records-match-by-field-names.kav) | Anonymous record types match only with the same field names: `(x: 1, z: 2)` is not a `(x: Int, y: Int)`. | compile error |
| 2.14 | [declared-types-stay-nominal.kav](declared-types-stay-nominal.kav) | A declared `type` is nominal: an anonymous record of the same shape is not one. | compile error |
| 2.14 | [one-named-field-makes-a-record.kav](one-named-field-makes-a-record.kav) | One named field still makes an anonymous record, and a parenthesized expression `(x)` with no field name is just that expression. | runs |
| 2.15 | [an-interface-value-is-not-cast-back.kav](an-interface-value-is-not-cast-back.kav) | There is no cast back from an interface value to its concrete type. | compile error |
| 2.15 | [interface-values-have-only-the-interfaces-methods.kav](interface-values-have-only-the-interfaces-methods.kav) | On an interface value only the interface's methods exist: the concrete type's fields can't be read through it. | compile error |
| 2.15, 2.8 | [only-implementers-fit-an-interface-value.kav](only-implementers-fit-an-interface-value.kav) | Only a value of a type that implements the interface fits an interface value, even when it has the methods. | compile error |
| 2.15, 2.7 | [a-value-fits-an-optional-interface.kav](a-value-fits-an-optional-interface.kav) | A value of a type that implements an interface fits where an optional of that interface is expected, as a `T` fits a `T?`. | runs |
| 2.18 | [a-view-cannot-change-its-string.kav](a-view-cannot-change-its-string.kav) | A view can't change the string it is part of: it has no changing methods. | compile error |
| 2.18 | [a-view-is-not-a-string.kav](a-view-is-not-a-string.kav) | A `StrView` is its own type: `to_string()` copies its text out when a `String` is needed. | compile error |
| 2.18 | [a-view-keeps-its-string-alive.kav](a-view-keeps-its-string-alive.kav) | A view keeps its string alive and keeps the text it had: it outlives the function that made the string, and the variable's next value doesn't change it; views can be stored in lists and records. | runs |
| 2.18 | [builder-push-takes-only-text.kav](builder-push-takes-only-text.kav) | A builder's `push` adds text (a `String` or a `StrView`); a number must be turned into text first. | compile error |
| 2.18 | [text-builder-replace-start-after-end-panics.kav](text-builder-replace-start-after-end-panics.kav) | A builder's `replace` from a start after its end is a panic (a contract), as `remove`'s is. | panic |
| 2.18 | [views-of-views-count-from-their-own-start.kav](views-of-views-count-from-their-own-start.kav) | a slice of a view, `v[start:end]`, counts characters from the view's own start and clamps as any slice does; `trim_start`, `trim_end` and `to_string` work on views of any script. | runs |
| 2.18 | [long-views-behave-as-short-ones.kav](long-views-behave-as-short-ones.kav) | A view of long text behaves as one of short text: it shows, compares and orders by its text; its slices (with `#` and steps too), trims, splits and lines are views; it keeps its string alive; a task or builder given it gets its text. | runs |
| 2.2 | [capacity-above-the-limit-panics.kav](capacity-above-the-limit-panics.kav) | `List.capacity(n)`, `Map.capacity(n)` and `Set.capacity(n)` with `n` above 4,294,967,294 (2³² − 2) panic. | runs |
| 2.2 | [capacity-below-zero-holds-nothing.kav](capacity-below-zero-holds-nothing.kav) | A capacity below 0 counts as 0, for maps and sets too: they are full at once, and adding to one panics. | panic |
| 2.12 | [json-objects-past-max-fields-are-an-error.kav](json-objects-past-max-fields-are-an-error.kav) | By default, parsing an object with more than `max_fields: 100_000` fields is an error, not a memory blow-up; 100_000 fields are read. | runs |
| 2.12 | [json-text-past-max-bytes-is-an-error.kav](json-text-past-max-bytes-is-an-error.kav) | By default, parsing text longer than `max_bytes: 64_000_000` is an error, `TooLarge`, not a memory blow-up. | runs |
| 2.2 | [a-ring-past-the-limit-panics.kav](a-ring-past-the-limit-panics.kav) | `Ring.capacity(n)` with `n` above 4,294,967,294 is a panic, as for a list. | panic |
| 2.2 | [a-list-key-goes-in-two-pairs-of-brackets.kav](a-list-key-goes-in-two-pairs-of-brackets.kav) | A key in brackets is one expression: a list key is written `{[["red", "big"]]: 3}`, and `{["red", "big"]: 3}` is an error that says so. | compile error |
| 2.2 | [a-worked-out-key-goes-in-brackets.kav](a-worked-out-key-goes-in-brackets.kav) | A key worked out by code goes in brackets, `{[k()]: 1}`; `{k(): 1}` reads as a block, and the error says to add them. | compile error |
| 2.2, 6.1 | [a-changing-method-on-a-dict-entry-changes-it.kav](a-changing-method-on-a-dict-entry-changes-it.kav) | `d[k].push(x)`, `pop`, `add`, `remove` change the value under the key in place; the variable it came from doesn't change. | runs |
| 2.2 | [a-changing-method-on-a-missing-dict-key-panics.kav](a-changing-method-on-a-missing-dict-key-panics.kav) | A changing method on a missing key panics, naming the key. | panic |
| 2.2 | [adding-into-a-missing-dict-key-panics.kav](adding-into-a-missing-dict-key-panics.kav) | `d[k] += v` with the key missing panics, naming the key, the same in every mode. | panic |
| 2.2 | [reading-a-dict-entry-gives-an-optional.kav](reading-a-dict-entry-gives-an-optional.kav) | A method that only reads a dict entry is an error that says to write `d[k]?.len()` or `(d[k] ?? default).len()`. | compile error |
| 2.7 | [an-optional-call-on-its-own-line-runs.kav](an-optional-call-on-its-own-line-runs.kav) | `x?.m()` on its own line calls `m` when `x` holds a value, and does nothing for `none`. | runs |
| 2.7, 2.2 | [an-optional-call-cannot-change-the-value-inside.kav](an-optional-call-cannot-change-the-value-inside.kav) | A changing method through `?.` is an error: it would change a copy; test first and change the value itself. | compile error |
| 2.19 | [slices-take-every-step-th-item.kav](slices-take-every-step-th-item.kav) | `xs[start:end:step]` gives the items from `start` up to, not including, `end`, every `step`th; each part is optional. | runs |
| 2.19 | [a-slice-out-of-range-is-clamped.kav](a-slice-out-of-range-is-clamped.kav) | A slice out of range is clamped, never a panic: a part past the end counts as the end, a computed part below 0 as before the first item, and a start after the end gives an empty slice. | runs |
| 2.19 | [text-slices-count-characters-and-clamp.kav](text-slices-count-characters-and-clamp.kav) | A slice of text counts characters, not bytes, and clamps as any slice does, ASCII or not, short or long. | runs |
| 2.19 | [a-negative-step-walks-backwards.kav](a-negative-step-walks-backwards.kav) | A negative step walks backwards, from `start` down to, not including, `end`; with it, a missing `start` is the last item and a missing `end` is before the first. | runs |
| 2.19 | [a-written-step-of-zero-is-an-error.kav](a-written-step-of-zero-is-an-error.kav) | A step of 0 written in a slice is a compile error. | compile error |
| 2.19 | [a-worked-out-step-of-zero-panics.kav](a-worked-out-step-of-zero-panics.kav) | A step of 0 worked out while the program runs is a panic. | panic |
| 2.19 | [hash-counts-from-the-end.kav](hash-counts-from-the-end.kav) | `#k` is the position `k` from the end, `len - k`, in an index or at either end of a slice; `#` covers the whole part after it, and `xs[#n:]` with `n` of 0 is empty. | runs |
| 2.19 | [hash-zero-as-an-index-is-out-of-range.kav](hash-zero-as-an-index-is-out-of-range.kav) | `#0` as an index is out of range, as `xs[xs.len()]` is. | panic |
| 2.19 | [a-negative-index-is-out-of-range.kav](a-negative-index-is-out-of-range.kav) | A plain number always counts from the start: a negative index is out of range, and the panic names it. | panic |
| 2.19 | [get-of-a-negative-index-is-none.kav](get-of-a-negative-index-is-none.kav) | `xs.get(i)` with a negative `i` gives `none`, as for any index out of range. | runs |
| 2.19 | [a-written-negative-index-is-an-error.kav](a-written-negative-index-is-an-error.kav) | A negative number written as an index is a compile error that names the `#` form. | compile error |
| 2.19 | [a-written-negative-slice-end-is-an-error.kav](a-written-negative-slice-end-is-an-error.kav) | A negative number written at an end of a slice is a compile error that names the `#` form. | compile error |
| 2.19 | [hash-is-only-inside-brackets.kav](hash-is-only-inside-brackets.kav) | `#` is written only inside `[ ]`; anywhere else it is a compile error. | compile error |
| 2.19 | [text-is-indexed-by-characters.kav](text-is-indexed-by-characters.kav) | Text is indexed and cut by characters, as `len()` counts them: `s[i]` is a `Char`, `s[#1]` the last one, and a slice is text. | runs |
| 2.19 | [a-character-out-of-range-panics.kav](a-character-out-of-range-panics.kav) | A text's character out of range is a panic that names the index and the text's length. | panic |
| 2.19 | [text-never-changes-in-place.kav](text-never-changes-in-place.kav) | Text never changes in place: setting a character of a `String` is a compile error. | compile error |
| 2.19 | [setting-a-slice-replaces-its-items.kav](setting-a-slice-replaces-its-items.kav) | `xs[a:b:step] = ys` replaces the items of a `let` list that the slice names with the items of `ys`, in order; `#k` sets an item from the end. | runs |
| 2.19 | [setting-a-slice-needs-as-many-items.kav](setting-a-slice-needs-as-many-items.kav) | A slice is set only with as many items as it has: another length is a panic that names both lengths. | panic |
| 2.19 | [a-list-has-one-dimension.kav](a-list-has-one-dimension.kav) | A list has one dimension: `rows[1, 2]` on a list is a compile error; nested lists chain, `rows[1][2]`. | compile error |
| 2.19 | [a-dict-has-no-slices.kav](a-dict-has-no-slices.kav) | A dict has keys, not positions: slicing it is a compile error. | compile error |
| 2.19 | [methods-that-sliced-are-gone.kav](methods-that-sliced-are-gone.kav) | The methods that did a slice's job (`slice`, `take`, `skip`, `reverse`, `truncate`, `view(start, end)`) are gone: each is a compile error that names the slice. | compile error |
| 2.19 | [a-slice-is-a-new-value.kav](a-slice-is-a-new-value.kav) | A slice is a new value: changing it never changes the list it came from, and changing the list never changes it. | runs |
| 2.19 | [a-slice-keeps-its-items-when-the-list-is-gone.kav](a-slice-keeps-its-items-when-the-list-is-gone.kav) | A slice of a list of text or records keeps its items, short or long, after the list it came from is gone or changed. | runs |
| 2.20 | [a-frozen-value-reads-as-its-type.kav](a-frozen-value-reads-as-its-type.kav) | Reading a frozen value works as on its type: fields, items, methods that don't change it, `for`, `print`, text, comparisons and `==`. | runs |
| 2.20 | [a-frozen-field-cant-be-assigned.kav](a-frozen-field-cant-be-assigned.kav) | Assigning a field of a frozen value is a compile error that says to call `unfreeze()`. | compile error |
| 2.20 | [a-frozen-list-cant-change-in-place.kav](a-frozen-list-cant-change-in-place.kav) | A method that changes a value in place, such as `push`, on a frozen value is a compile error. | compile error |
| 2.20 | [a-frozen-item-cant-be-assigned.kav](a-frozen-item-cant-be-assigned.kav) | Assigning an item of a frozen list or dict is a compile error. | compile error |
| 2.20 | [a-frozen-value-cant-take-op-assign.kav](a-frozen-value-cant-take-op-assign.kav) | `+=` and the other `op=` on a frozen value are compile errors. | compile error |
| 2.20 | [a-frozen-value-cant-go-to-inout.kav](a-frozen-value-cant-go-to-inout.kav) | Passing a frozen value, or a part of it, to an `inout` parameter is a compile error. | compile error |
| 2.20 | [a-plain-value-goes-into-a-frozen-one-as-a-copy.kav](a-plain-value-goes-into-a-frozen-one-as-a-copy.kav) | A plain `T` goes where a `Frozen<T>` is written, as a copy: changing the plain value later doesn't change the frozen one. | runs |
| 2.20 | [a-plain-value-is-not-a-sealed-one.kav](a-plain-value-is-not-a-sealed-one.kav) | A plain `T` doesn't go where a sealed `Frozen<T, K>` is written: only `.freeze(key: k)` makes one. | compile error |
| 2.20 | [a-frozen-value-prints-as-its-value.kav](a-frozen-value-prints-as-its-value.kav) | A frozen value prints, turns into text and encodes to JSON as its `T`, with nothing to say it is frozen. | runs |
| 2.20 | [parts-of-a-frozen-value-stay-frozen.kav](parts-of-a-frozen-value-stay-frozen.kav) | A part read out of a value frozen all the way down is frozen too: a field, an item, a slice, a `for` loop's item, and a name a pattern takes it apart into. | compile error |
| 2.20 | [parts-of-a-frozen-value-read-as-their-type.kav](parts-of-a-frozen-value-read-as-their-type.kav) | A part of a frozen value that can't change in place keeps its plain type, a part of a sealed value is frozen without the key, and `unfreeze()` gives a copy of a part that can change. | runs |
| 2.20 | [items-a-method-gives-stay-frozen.kav](items-a-method-gives-stay-frozen.kav) | An item, or a collection of items, that a method gives out of a value frozen all the way down is frozen too, so changing it is a compile error. | compile error |
| 2.20 | [items-a-method-gives-read-as-their-type.kav](items-a-method-gives-read-as-their-type.kav) | An item a method gives out of a frozen value reads as its type, and `unfreeze()` gives a copy of it that can change; a result the call makes, such as `map`'s list, is plain. | runs |
| 2.20 | [a-result-a-method-makes-is-plain.kav](a-result-a-method-makes-is-plain.kav) | A result a method of a frozen value makes, such as the dict `map_values` gives, is plain and can change; items of the frozen value inside it stay frozen. | runs |
| 2.20 | [a-function-given-frozen-items-gets-them-frozen.kav](a-function-given-frozen-items-gets-them-frozen.kav) | A function given to a method of a value frozen all the way down gets the items frozen, a built-in method or one added with `extend<T> [T]`, so changing one, or what it gives back, is a compile error. | compile error |
| 2.20 | [items-given-to-a-function-read-as-their-type.kav](items-given-to-a-function-read-as-their-type.kav) | A function given to a method of a frozen value reads its frozen items as their type, `o.unfreeze()` gives a copy of one that can change, and the list `map` makes has the type the function gives back. | runs |
| 2.20 | [a-plain-parameter-must-only-read-a-frozen-item.kav](a-plain-parameter-must-only-read-a-frozen-item.kav) | A function given a frozen value's items whose parameter is written as a plain type, a named function or a lambda, must only read that parameter: one that keeps the item or gives it back is a compile error. | compile error |
| 2.20 | [a-plain-parameter-that-only-reads-takes-frozen-items.kav](a-plain-parameter-that-only-reads-takes-frozen-items.kav) | A function given a frozen value's items whose parameter is written as a plain type takes them when it only reads that parameter, a named function or a lambda, for a built-in method or one added with `extend<T> [T]`. | runs |
| 2.20 | [a-method-that-gives-self-back-refuses-a-frozen-value.kav](a-method-that-gives-self-back-refuses-a-frozen-value.kav) | A method called on a frozen value must only read `self`: one that gives it back is a compile error. | compile error |
| 2.20 | [a-function-that-passes-a-parameter-on-refuses-a-frozen-value.kav](a-function-that-passes-a-parameter-on-refuses-a-frozen-value.kav) | A function that passes its parameter to one that does more than read it doesn't only read it either. | compile error |
| 2.20 | [a-sealed-value-needs-its-key.kav](a-sealed-value-needs-its-key.kav) | `unfreeze()` without a key on a sealed value is a compile error. | compile error |
| 2.20 | [a-key-of-the-wrong-type-is-a-compile-error.kav](a-key-of-the-wrong-type-is-a-compile-error.kav) | The key given to `unfreeze` must be of the type the value was sealed with. | compile error |
| 2.20 | [a-value-without-a-key-takes-none.kav](a-value-without-a-key-takes-none.kav) | `unfreeze(key: …)` on a value frozen without a key is a compile error. | compile error |
| 2.20 | [a-frozen-value-cant-be-frozen-again.kav](a-frozen-value-cant-be-frozen-again.kav) | Freezing a value that is already frozen is a compile error. | compile error |
| 2.20 | [only-a-frozen-value-unfreezes.kav](only-a-frozen-value-unfreezes.kav) | Unfreezing a value that isn't frozen is a compile error. | compile error |
| 2.20 | [nested-is-written-true-or-false.kav](nested-is-written-true-or-false.kav) | `nested:` is written `true` or `false`, as it is part of the frozen value's type. | compile error |
| 2.20 | [unfreeze-gives-a-copy-that-can-change.kav](unfreeze-gives-a-copy-that-can-change.kav) | `unfreeze()` gives a copy that can change all the way down; the frozen value stays as it was. | runs |
| 2.20 | [a-frozen-let-may-hold-another-frozen-value.kav](a-frozen-let-may-hold-another-frozen-value.kav) | A `let` holding a frozen value may be given another frozen value of its type: only what the value holds is fixed. | runs |
| 2.20, 2.4 | [with-on-a-frozen-record-gives-a-plain-value.kav](with-on-a-frozen-record-gives-a-plain-value.kav) | `f with { … }` on a frozen record gives a new value that isn't frozen. | runs |
| 2.20 | [freeze-is-deep-by-default.kav](freeze-is-deep-by-default.kav) | `freeze()` freezes the whole value: the lists, dicts and records inside it can't change either. | compile error |
| 2.20 | [nested-false-freezes-only-the-top-level.kav](nested-false-freezes-only-the-top-level.kav) | `freeze(nested: false)` freezes only the top level: the values inside its items may still change in place, sealed with a key too. | runs |
| 2.20 | [nested-false-still-freezes-its-own-items.kav](nested-false-still-freezes-its-own-items.kav) | A value frozen with `nested: false` still can't have its own fields and items assigned, added or taken away. | compile error |
| 2.20 | [a-frozen-value-goes-to-a-function-that-only-reads.kav](a-frozen-value-goes-to-a-function-that-only-reads.kav) | A frozen value goes where a plain type is written to a function, or a method's `self`, that only reads it, also through other functions that only read. | runs |
| 2.20 | [a-function-that-keeps-a-parameter-refuses-a-frozen-value.kav](a-function-that-keeps-a-parameter-refuses-a-frozen-value.kav) | A frozen value given to a function that does more than read that parameter, such as giving it back, is a compile error that says why. | compile error |
| 2.20 | [a-function-that-gives-back-a-part-refuses-a-frozen-value.kav](a-function-that-gives-back-a-part-refuses-a-frozen-value.kav) | A function that gives back a part of its parameter that could change in place, or keeps one, doesn't only read it, so a frozen value given to it is a compile error; a part that can't change in place may go anywhere. | compile error |
| 2.20 | [a-frozen-value-is-not-a-plain-value-elsewhere.kav](a-frozen-value-is-not-a-plain-value-elsewhere.kav) | Outside a call to a function that only reads it, a frozen value doesn't go where a plain type is written; where the type is worked out, it stays frozen. | compile error |
| 2.20, 2.3 | [a-frozen-value-is-not-a-plain-tuple-part.kav](a-frozen-value-is-not-a-plain-tuple-part.kav) | A frozen value doesn't go into a tuple's part where a plain type is written, as it doesn't go into a plain variable. | compile error |
| 2.20 | [a-key-seals-a-frozen-value.kav](a-key-seals-a-frozen-value.kav) | `x.freeze(key: k)` gives a `Frozen<T, K>` that reads as its value and opens only with `unfreeze(key:)` and an equal key. | runs |
| 2.20 | [a-wrong-key-is-an-error.kav](a-wrong-key-is-an-error.kav) | `unfreeze(key: k)` with a key of the right type that isn't equal to the one the value was sealed with fails with an `Error` the program handles. | runs |
| 2.20 | [a-match-reads-a-frozen-union.kav](a-match-reads-a-frozen-union.kav) | A `match` on a frozen value reads its parts as on its type; an arm that names the whole value keeps it frozen. | runs |
| 2.20 | [a-match-on-a-sealed-value-reads-or-names-it.kav](a-match-on-a-sealed-value-reads-or-names-it.kav) | A `match` on a sealed value that both reads its parts and names the whole value in another arm is a compile error. | compile error |
| 2.20 | [a-private-key-seals-for-other-modules/](a-private-key-seals-for-other-modules/src/main.kav) | When a sealed value's key type is private to its module, `unfreeze(key: …)` anywhere else is a compile error that names the module, even with a key of that type. | compile error |
| 2.20 | [a-sealed-value-prints-as-its-value-in-generic-code.kav](a-sealed-value-prints-as-its-value-in-generic-code.kav) | In generic code, a sealed value prints and turns into text as its value, never showing its key. | runs |
| 2.20 | [a-sealed-value-inside-other-values-prints-as-its-value.kav](a-sealed-value-inside-other-values-prints-as-its-value.kav) | A sealed value inside another value (a record's field, a list's item, an optional, a dict's value) prints as its value, never its key. | runs |
| 2.20 | [a-sealed-value-compares-as-its-value.kav](a-sealed-value-compares-as-its-value.kav) | A sealed value compares as its value: `==` and ordering, in generic code and inside other values, never look at its key. | runs |
| 2.20 | [a-sealed-value-hashes-as-its-value.kav](a-sealed-value-hashes-as-its-value.kav) | A sealed value hashes as its value: as set items, equal values sealed with different keys are one item. | runs |
| 2.20 | [a-sealed-value-encodes-to-json-as-its-value.kav](a-sealed-value-encodes-to-json-as-its-value.kav) | `json.stringify` writes a sealed value as its value, alone or inside another value, never its key. | runs |
| 2.21 | [distinct-types-hold-a-value.kav](distinct-types-hold-a-value.kav) | A distinct type is made from the value it holds, gives it back as `.value`, compares, sorts and prints as that value, works as a dict key, and is written to and read from JSON as that value. | runs |
| 2.21 | [distinct-types-are-not-mixed.kav](distinct-types-are-not-mixed.kav) | A value of a distinct type is never mixed with the type it holds or with another distinct type. | compile error |
| 2.21 | [distinct-types-have-no-arithmetic.kav](distinct-types-have-no-arithmetic.kav) | A distinct type has no arithmetic: work on its `.value` and make a new one. | compile error |
| 2.21 | [distinct-types-are-not-summed.kav](distinct-types-are-not-summed.kav) | `sum` adds numbers, so a lambda giving a distinct type is a compile error: sum its `.value`. | compile error |
| 2.21 | [distinct-types-hold-built-in-values.kav](distinct-types-hold-built-in-values.kav) | A distinct type holds a built-in number, `Bool`, `Char` or `String`, nothing else. | compile error |
| 2.21 | [distinct-types-have-no-methods-yet.kav](distinct-types-have-no-methods-yet.kav) | A distinct type has no methods of its own yet: `extend` of one is a compile error. | compile error |
| 2.22 | [a-stream-reads-each-item-through-every-step.kav](a-stream-reads-each-item-through-every-step.kav) | Each item of a stream goes through every step before the next is read; on a list, each step runs over the whole list first. | runs |
| 2.22 | [a-list-a-range-or-a-receiver-is-a-stream.kav](a-list-a-range-or-a-receiver-is-a-stream.kav) | A list, a range or a channel's receiver can be given where a stream is expected, and is read item by item. | runs |
| 2.22 | [a-stream-method-stops-at-its-answer.kav](a-stream-method-stops-at-its-answer.kav) | A method that has its answer stops reading a stream. | runs |
| 2.22 | [to-list-keeps-a-streams-items.kav](to-list-keeps-a-streams-items.kav) | `to_list()` reads a stream to its end and keeps its items in a list. | runs |
| 2.22 | [a-stream-is-read-once.kav](a-stream-is-read-once.kav) | Reading a stream a second time is a compile error that says to keep it with `.to_list()`. | compile error |
| 2.22 | [a-stream-given-away-is-read.kav](a-stream-given-away-is-read.kav) | Giving a stream to a variable or a parameter gives it away. | compile error |
| 2.22 | [a-stream-read-in-each-arm-is-read-once.kav](a-stream-read-in-each-arm-is-read-once.kav) | Reading a stream in each arm of an `if` reads it once. | runs |
| 2.22 | [a-stream-read-in-a-loop-is-an-error.kav](a-stream-read-in-a-loop-is-an-error.kav) | Reading a stream in a loop that comes round again is a compile error. | compile error |
| 2.22 | [a-stream-is-not-a-list.kav](a-stream-is-not-a-list.kav) | A stream given where a list is expected is a compile error that says to write `.to_list()`. | compile error |
| 2.22 | [a-stream-has-no-method-that-needs-every-item.kav](a-stream-has-no-method-that-needs-every-item.kav) | A list method that needs every item, as `sort`, is a compile error on a stream that says to write `.to_list()` first. | compile error |
| 2.22 | [a-stream-in-a-list-or-a-lambda-is-an-error.kav](a-stream-in-a-list-or-a-lambda-is-an-error.kav) | A list, dict, set or tuple can't hold a stream, and a lambda or a task can't use one, for now. | compile error |
| 2.6 | [enum-variants-carry-text.kav](enum-variants-carry-text.kav) | An enum's variants may carry text: `value()` gives it, `from(text)` gives the variant or `none`. | runs |
| 2.6 | [variant-text-leaves-the-name-as-it-is.kav](variant-text-leaves-the-name-as-it-is.kav) | A variant with text still prints as its name; `name()` and `parse` stay by name. | runs |
| 2.6 | [match-on-variants-with-text.kav](match-on-variants-with-text.kav) | A `match` on variants that carry text works as on any enum. | runs |
| 2.6 | [variant-text-is-any-text.kav](variant-text-is-any-text.kav) | A variant's text may hold spaces, dots, any script, a quote, or nothing. | runs |
| 2.6 | [enum-text-is-all-or-none.kav](enum-text-is-all-or-none.kav) | Every variant carries text, or none does. | compile error |
| 2.6 | [enum-text-is-unique.kav](enum-text-is-unique.kav) | No two variants carry the same text. | compile error |
| 2.6 | [enum-values-are-all-numbers-or-all-text.kav](enum-values-are-all-numbers-or-all-text.kav) | One type's values are all numbers or all text. | compile error |
| 2.6 | [enum-text-needs-variants-without-fields.kav](enum-text-needs-variants-without-fields.kav) | Only an enum's variants carry text. | compile error |
| 2.6 | [variant-text-has-nothing-filled-in.kav](variant-text-has-nothing-filled-in.kav) | A variant's text has no `{…}` to fill in. | compile error |
| 2.6 | [a-variant-name-has-no-dots.kav](a-variant-name-has-no-dots.kav) | A dot in a variant's name is refused, with the text form to write: `US = "U.S"`. | compile error |
| 2.6 | [a-variant-name-has-no-spaces.kav](a-variant-name-has-no-spaces.kav) | A space in a variant's name is refused, with the text form to write. | compile error |
| 2.6 | [a-variant-is-a-name-not-text.kav](a-variant-is-a-name-not-text.kav) | A variant written as text (`"INDIA" \| "US"`) is refused, with the form to write: `India = "INDIA"`. | compile error |
| 2.12 | [json-writes-and-reads-variant-text.kav](json-writes-and-reads-variant-text.kav) | JSON writes a variant's text and reads it back from that text only. | runs |
| 2.12 | [json-writes-variant-numbers.kav](json-writes-variant-numbers.kav) | JSON writes a variant's number and reads it back from the number only. | runs |
| 2.12 | [json-keys-of-variants-with-values.kav](json-keys-of-variants-with-values.kav) | A dict key that is a variant with a value is written as that value. | runs |
| 2.12 | [json-schema-of-variants-with-values.kav](json-schema-of-variants-with-values.kav) | A schema lists an enum's texts or numbers. | runs |
| 2.2 | [swap-changes-two-items-in-place.kav](swap-changes-two-items-in-place.kav) | `xs.swap(i, j)` swaps two items of a `let` list in place: numbers, text, records and tuples. | runs |
| 2.2 | [swapping-an-item-with-itself-changes-nothing.kav](swapping-an-item-with-itself-changes-nothing.kav) | `xs.swap(i, i)` changes nothing. | runs |
| 2.2 | [swap-works-on-an-item-and-a-dict-entry.kav](swap-works-on-an-item-and-a-dict-entry.kav) | `swap` changes a list held in an item, a field or a dict entry where it is. | runs |
| 2.2 | [swap-out-of-range-panics.kav](swap-out-of-range-panics.kav) | `swap` with an index out of range panics with the message `xs[i]` gives. | panic |
| 2.2 | [swap-needs-a-let.kav](swap-needs-a-let.kav) | `swap` changes the list, so like `push` it is a compile error on a `const`. | compile error |
| 2.11 | [secret-cannot-be-printed-among-values.kav](secret-cannot-be-printed-among-values.kav) | A secret value must not flow into print, whichever of its values it is. | compile error |
| 2.6 | [an-inline-union-holds-any-of-its-members.kav](an-inline-union-holds-any-of-its-members.kav) | A value of any member type fits where an inline union is expected, as it is, and prints as its member does. | runs |
| 2.6 | [a-match-on-an-inline-union-covers-every-member.kav](a-match-on-an-inline-union-covers-every-member.kav) | A `match` on an inline union covers every member, each with an arm `name: Type`. | compile error |
| 2.6 | [an-inline-union-member-must-be-known.kav](an-inline-union-member-must-be-known.kav) | A value whose member can't be told from its type, such as `[]` for `[Int] \| [String]`, is a compile error. | compile error |
| 2.6 | [an-inline-union-fits-a-wider-one.kav](an-inline-union-fits-a-wider-one.kav) | An inline union fits where one with more members is expected; a number literal takes its own default type. | runs |
| 2.6 | [a-type-name-for-an-inline-union.kav](a-type-name-for-an-inline-union.kav) | `type Item = String \| Int` names an inline union when every member is a type; otherwise the line declares variants. | runs |
| 2.6 | [none-in-an-inline-union-makes-it-optional.kav](none-in-an-inline-union-makes-it-optional.kav) | `none` as a member makes an inline union optional. | runs |
| 2.6 | [inline-union-values-compare-by-member-and-value.kav](inline-union-values-compare-by-member-and-value.kav) | Two inline union values are equal when they hold the same member with equal values. | runs |
| 2.6 | [an-inline-union-has-no-methods-of-its-own.kav](an-inline-union-has-no-methods-of-its-own.kav) | No method can be called on an inline union value directly. | compile error |
| 2.6 | [a-method-on-an-inline-union-helps-to-check-first.kav](a-method-on-an-inline-union-helps-to-check-first.kav) | Calling a method on an inline union is a compile error whose help line says to check the member first. | compile error |
| 2.6 | [branches-of-different-types-help-to-write-the-union.kav](branches-of-different-types-help-to-write-the-union.kav) | Branches that give different types are a compile error whose help line says to write the union. | compile error |
| 2.6 | [a-member-written-twice-is-an-error.kav](a-member-written-twice-is-an-error.kav) | Each member of an inline union is written once. | compile error |
| 2.6 | [inline-unions-write-and-read-json.kav](inline-unions-write-and-read-json.kav) | JSON writes an inline union's value as it is; `json.decode` takes the first member the JSON fits. | runs |
| 2.6 | [members-alike-in-json-cant-be-decoded.kav](members-alike-in-json-cant-be-decoded.kav) | `json.decode` into an inline union with two members whose JSON looks the same is a compile error. | compile error |
| 2.6 | [json-that-fits-no-member-is-a-problem.kav](json-that-fits-no-member-is-a-problem.kav) | `json.decode` into an inline union gives a problem at the path of each value that fits none of its members. | runs |
| 2.6 | [an-inline-union-can-be-a-key.kav](an-inline-union-can-be-a-key.kav) | An inline union may be a dict's key or a set's item; keys compare by member and value. | runs |
| 2.6 | [an-arm-takes-several-members.kav](an-arm-takes-several-members.kav) | A `match` arm may take several members at once, `v: Int \| String =>`, naming the smaller union. | runs |
| 2.6 | [a-type-parameter-cant-be-a-member.kav](a-type-parameter-cant-be-a-member.kav) | A type parameter as a member of an inline union is a compile error whose help line says to declare a union with variants. | compile error |
| 2.6 | [an-inline-union-cant-hold-itself.kav](an-inline-union-cant-hold-itself.kav) | An inline union that holds itself through an alias is a compile error whose help line says to declare a union with variants. | compile error |
| 2.15 | [is-narrows-an-inline-union.kav](is-narrows-an-inline-union.kav) | `x is T` narrows `x` inside `if` and after `and`; `else` has the members left. | runs |
| 2.15 | [is-checks-an-interface-value.kav](is-checks-an-interface-value.kav) | `x is T` checks the type an interface value holds, and narrows it. | runs |
| 2.15 | [is-takes-several-members.kav](is-takes-several-members.kav) | `x is A \| B` checks for several members at once; inside, `x` is the smaller union, and `else` has the members left. | runs |
| 2.15 | [a-match-checks-the-type-an-interface-value-holds.kav](a-match-checks-the-type-an-interface-value-holds.kav) | A `match` arm `c: Circle =>` takes an interface value holding a `Circle`, as `is` checks it. | runs |
| 2.15 | [a-match-on-an-interface-value-needs-a-wildcard.kav](a-match-on-an-interface-value-needs-a-wildcard.kav) | A `match` on an interface value needs a `_ =>` arm. | compile error |
| 2.15 | [an-arm-with-a-type-that-doesnt-implement-the-interface.kav](an-arm-with-a-type-that-doesnt-implement-the-interface.kav) | A `match` arm with a type that doesn't implement the interface is a compile error. | compile error |
| 2.15 | [is-checks-a-variant.kav](is-checks-a-variant.kav) | `x is Union.Variant` checks a declared union's variant. | runs |
| 2.15 | [is-checks-a-generic-types-arguments.kav](is-checks-a-generic-types-arguments.kav) | `x is T` checks a generic type's arguments too: a `Slot<String>` is not a `Slot<Int>`, inside a generic function as well. | runs |
| 2.15 | [is-checks-the-arguments-a-value-was-made-with.kav](is-checks-the-arguments-a-value-was-made-with.kav) | `x is T` checks the type arguments a generic value was made with, even when its fields don't show them: an empty list, `none`, a function or an interface value. | runs |
| 2.15 | [is-checks-the-arguments-of-a-value-in-its-drop.kav](is-checks-the-arguments-of-a-value-in-its-drop.kav) | Inside its `drop`, a value keeps the type arguments it was made with: a `Res<String>` holding an empty list is not a `Res<Int>`. | runs |
| 2.15 | [is-checks-the-arguments-of-a-taken-value.kav](is-checks-the-arguments-of-a-taken-value.kav) | `take` on a channel of `[String]` gives a `Taken<[String]>`, not a `Taken<[Int]>`, even holding an empty list or `Closed`. | runs |
| 2.15 | [is-checks-the-arguments-cli-parse-made-a-value-with.kav](is-checks-the-arguments-cli-parse-made-a-value-with.kav) | `cli.parse<Options<String>>()` makes an `Options<String>`, not an `Options<Int>`, even when its fields don't show it. | runs |
| 2.15 | [an-is-check-known-while-compiling-warns.kav](an-is-check-known-while-compiling-warns.kav) | A type check the compiler can already answer is a warning. | warning |
| 2.15 | [is-on-an-optional-names-the-value.kav](is-on-an-optional-names-the-value.kav) | `x is T` on an optional is a compile error that names the value and says to compare with `none`. | compile error |
| 2.15 | [is-with-a-type-not-a-member-is-an-error.kav](is-with-a-type-not-a-member-is-an-error.kav) | `x is T` with `T` not a member of `x`'s inline union is a compile error. | compile error |
| 2.15 | [is-does-not-narrow-a-name-the-block-assigns.kav](is-does-not-narrow-a-name-the-block-assigns.kav) | Narrowing holds only for a name the block doesn't assign to. | compile error |
| 1.6, 2.15 | [is-is-a-name-elsewhere.kav](is-is-a-name-elsewhere.kav) | `is` is a keyword only between a value and a type. | runs |
| 2.1 | [a-bool-is-not-converted-to-a-number.kav](a-bool-is-not-converted-to-a-number.kav) | `Int(true)` is a compile error: a `Bool` doesn't convert to a number. | compile error |
| 2.4 | [a-record-may-have-no-fields.kav](a-record-may-have-no-fields.kav) | A record type may have no fields. | runs |
| 2.6 | [a-union-may-have-one-variant.kav](a-union-may-have-one-variant.kav) | A union may have a single variant. | runs |
| 2.6 | [a-variant-may-hold-its-own-union.kav](a-variant-may-hold-its-own-union.kav) | A variant's field may have its own union as its type. | runs |
| 2.9 | [a-ranged-int-is-not-an-int.kav](a-ranged-int-is-not-an-int.kav) | An `Int<range: …>` doesn't fit where an `Int` is expected. | compile error |
| 2.9 | [generic-code-may-print-any-type.kav](generic-code-may-print-any-type.kav) | Generic code may print a value of a type parameter with no bound. | runs |
| 2.9 | [a-method-on-an-unbounded-type-parameter-is-an-error.kav](a-method-on-an-unbounded-type-parameter-is-an-error.kav) | A type parameter with no bound has no methods. | compile error |
