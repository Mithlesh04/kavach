# 14. Standard library

Conformance tests for spec chapter [14. Standard library](../../../docs/spec/14-standard-library/README.md). Format: [../README.md](../README.md).

The tests are listed in five files, by area:

| Area | Sections | List |
|---|---|---|
| The core modules | 14.1 to 14.9 | Below |
| Networking | 14.10, 14.11, 14.14 | [network.md](network.md) |
| Services and tools | 14.12, 14.13, 14.15, 14.16, 14.19 to 14.21, 14.23, 14.32, 14.36, 14.37 | [services-and-tools.md](services-and-tools.md) |
| The machine and media | 14.17, 14.18, 14.22, 14.24 to 14.31, 14.33, 14.38 | [machine-and-media.md](machine-and-media.md) |
| Tables | 14.34 | [tables.md](tables.md) |

The folder [sounds/](sounds/README.md) holds the tiny sound files the std.audio tests embed.

## The core modules

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 14.1 | [files-need-fs.kav](files-need-fs.kav) | Calling std.fs needs the Fs capability. | compile error |
| 14.1 | [unknown-modules-are-errors.kav](unknown-modules-are-errors.kav) | Only the modules of chapter 14 exist in `std`. | compile error |
| 14.1 | [std-types-are-named-by-use.kav](std-types-are-named-by-use.kav) | `use std.time.{Date}` names the type itself, which makes values and is checked like any type. | compile error |
| 14.1 | [a-standard-type-name-means-the-used-modules.kav](a-standard-type-name-means-the-used-modules.kav) | A standard type's name alone means the one from the module this module uses, not one from a module a used module uses. | runs |
| 14.1 | [a-name-only-an-inner-part-has-is-not-shared.kav](a-name-only-an-inner-part-has-is-not-shared.kav) | A type that only an inner part of a standard module has doesn't make a name shared. | runs |
| 14.1 | [a-standard-type-name-two-used-modules-have-is-an-error.kav](a-standard-type-name-two-used-modules-have-is-an-error.kav) | When two used standard modules have a type of one name, the name alone is a compile error that names both. | compile error |
| 14.1 | [runtime-functions-are-not-named-alone.kav](runtime-functions-are-not-named-alone.kav) | `use std.fs.{read_text}` is a compile error: a function the runtime provides is called through its module. | compile error |
| 14.1 | [std-hooks-are-only-for-the-standard-library.kav](std-hooks-are-only-for-the-standard-library.kav) | The functions the standard library's Kavach code is built on (`log.metric_id`, `process.start_id` and the others ending in `_id`) are refused outside the standard library. | compile error |
| 14.2 | [number-methods.kav](number-methods.kav) | Numbers have abs, min, max and clamp. | runs |
| 14.2 | [text-methods.kav](text-methods.kav) | Text has replace, lines, chars and index_of, and slices; positions count characters. | runs |
| 14.2 | [text-split.kav](text-split.kav) | split returns the parts between separators, empty parts included. | runs |
| 14.2 | [a-char-says-what-kind-it-is.kav](a-char-says-what-kind-it-is.kav) | A `Char` says what kind it is: `is_digit` (only `0` to `9`), `is_letter`, `is_alphanumeric`, `is_whitespace`, `is_upper`, `is_lower`. | runs |
| 14.2 | [list-methods.kav](list-methods.kav) | Lists have join, sort, sort_by, find, count, index_of, min and max, and slices give a reversed copy, the first items and the rest. | runs |
| 14.2 | [list-slice-takes-a-range-of-items.kav](list-slice-takes-a-range-of-items.kav) | `xs[start:end]` gives items `start..end`, both clamped to the list: a computed start below 0 counts as the start. | runs |
| 14.2 | [chars-join-and-text-contains-a-char.kav](chars-join-and-text-contains-a-char.kav) | A `[Char]` joins into text, and `contains` looks for a `Char` as for a `String`. | runs |
| 14.2 | [pop-takes-the-last-item.kav](pop-takes-the-last-item.kav) | `xs.pop()` takes out and gives the last item, or `none` for an empty list; a copy made before keeps it. | runs |
| 14.2 | [pop-on-a-const-list-is-an-error.kav](pop-on-a-const-list-is-an-error.kav) | `xs.pop()` changes `xs`, so `xs` must be a `let`. | compile error |
| 14.2 | [sets-hold-each-value-once.kav](sets-hold-each-value-once.kav) | A set holds each value once and keeps insertion order. | runs |
| 14.2, 2.2 | [sets-walk-like-lists.kav](sets-walk-like-lists.kav) | A set has `any`, `all`, `count`, `sum` and `find` over its values in insertion order, whatever they hold. | runs |
| 14.2, 2.2 | [set-map-and-filter-give-sets.kav](set-map-and-filter-give-sets.kav) | A set's `map` and `filter` give a new set in insertion order, equal results kept once, on sets of any values and inside lists and records. | runs |
| 14.2 | [other-languages-method-names-say-kavachs.kav](other-languages-method-names-say-kavachs.kav) | `some` on a list is a compile error that names `any(test)`. | compile error |
| 14.2 | [every-on-a-set-names-all.kav](every-on-a-set-names-all.kav) | `every` on a set is a compile error that names `all(test)`. | compile error |
| 14.2 | [each-names-for-each.kav](each-names-for-each.kav) | `each` on a list is a compile error that names `for_each(f)`. | compile error |
| 14.2 | [includes-names-contains.kav](includes-names-contains.kav) | `includes` is a compile error that names `contains(x)`. | compile error |
| 14.2 | [a-dicts-contains-names-contains-key.kav](a-dicts-contains-names-contains-key.kav) | `contains`, `has` and `has_key` on a dict are compile errors that name Kavach's `contains_key(key)`. | compile error |
| 14.2, 1.5 | [camel-case-method-names-name-snake-case.kav](camel-case-method-names-name-snake-case.kav) | A camelCase method name is a compile error that names Kavach's `snake_case` method. | compile error |
| 14.2 | [lists-and-sets-walk-with-for-each-and-find-index.kav](lists-and-sets-walk-with-for-each-and-find-index.kav) | `for_each`, `find_index` and `find_last_index` on lists of any values, and `for_each` on sets. | runs |
| 14.2 | [set-changes-need-a-var.kav](set-changes-need-a-var.kav) | Changing a set with `add` or `remove` needs a `let`. | compile error |
| 14.2 | [text-pads-words-and-capitals.kav](text-pads-words-and-capitals.kav) | Text pads, splits into words, capitalizes, finds blank text, trims one side, counts and finds the last part, and removes a prefix or suffix, with methods; a slice cuts it short. | runs |
| 14.2 | [float-near.kav](float-near.kav) | `x.near(y)` is true for floats equal but for rounding, never for `NaN`. | runs |
| 14.2 | [sort-puts-nan-last.kav](sort-puts-nan-last.kav) | `NaN` sorts after every number, so a list holding one still sorts. | runs |
| 14.2 | [sort-by-needs-an-ordered-key.kav](sort-by-needs-an-ordered-key.kav) | `sort_by`'s key must have an order: a record key is a compile error, not a list left unsorted. | compile error |
| 14.2 | [floor-division-and-decimal-rounding.kav](floor-division-and-decimal-rounding.kav) | `x.div_floor(n)` rounds down and `x.mod(n)` has the sign of `n`; `d.round(places)` rounds a half away from zero and `d.round_even(places)` to the even digit. | runs |
| 14.2 | [float-bits-round-trip.kav](float-bits-round-trip.kav) | `x.bits()` gives a `Float`'s IEEE 754 bits; `Float.from_bits(n)` gives it back. | runs |
| 14.2 | [fract-is-the-part-above-the-floor.kav](fract-is-the-part-above-the-floor.kav) | `x.fract()` is `x - math.floor(x)`, never negative, for `Float` and `Float32`. | runs |
| 14.2 | [abs-of-the-smallest-int-panics.kav](abs-of-the-smallest-int-panics.kav) | `abs` of a whole number's smallest value doesn't fit, so it panics. | panic |
| 14.2, 5.6 | [checked-arithmetic-gives-none-on-overflow.kav](checked-arithmetic-gives-none-on-overflow.kav) | `checked_sub`, `checked_mul` and `checked_div` give `none` when the result doesn't fit, and the value when it does. | runs |
| 14.2 | [decimal-round-to-negative-places-panics.kav](decimal-round-to-negative-places-panics.kav) | `d.round(places)` with `places` below 0 panics. | panic |
| 14.2 | [div-floor-by-zero-panics.kav](div-floor-by-zero-panics.kav) | `x.div_floor(n)` with `n` of 0 panics, as `/` does. | panic |
| 14.2 | [find-and-index-of-give-none-when-missing.kav](find-and-index-of-give-none-when-missing.kav) | `find` and `index_of` give `none` when no item matches, and the first match when several do; `count` gives 0 for none. | runs |
| 14.2 | [float-min-max-and-clamp.kav](float-min-max-and-clamp.kav) | `min`, `max` and `clamp` work on floats and sized whole numbers as on `Int`. | runs |
| 14.2 | [join-needs-text-items.kav](join-needs-text-items.kav) | `join` is for lists of `String` or `Char`; a list of numbers is a compile error. | compile error |
| 14.2 | [mod-by-zero-panics.kav](mod-by-zero-panics.kav) | `x.mod(n)` with `n` of 0 panics, as `%` does. | panic |
| 14.2 | [near-allows-for-the-type.kav](near-allows-for-the-type.kav) | `x.near(y)` allows one billionth for a `Float` (`1e-12` near zero), and one hundred-thousandth for a `Float32` (`1e-6` near zero). | runs |
| 14.2 | [set-methods-on-empty-and-missing-values.kav](set-methods-on-empty-and-missing-values.kav) | A set has `contains`, `len`, `is_empty` and `to_list`; removing a value that isn't there changes nothing, and an empty set prints as `Set.of()`. | runs |
| 14.2 | [sets-hold-equal-values-once.kav](sets-hold-equal-values-once.kav) | A set holds each value once by value, as `==` compares: equal lists, tuples, records and maps are one item. | runs |
| 14.2 | [sort-by-keeps-equal-keys-in-order.kav](sort-by-keeps-equal-keys-in-order.kav) | `sort_by` keeps items with equal keys in the order they had, in a long list too. | runs |
| 14.2 | [sort-needs-items-with-an-order.kav](sort-needs-items-with-an-order.kav) | `sort()` is for lists of values with an order; a list of records has none, so sorting it is a compile error. | compile error |
| 14.2 | [sort-and-slices-give-copies.kav](sort-and-slices-give-copies.kav) | `sort`, `sort_by` and the slice `xs[::-1]` give a new list; the list they are made from doesn't change. | runs |
| 14.2 | [first-and-rest-past-the-end.kav](first-and-rest-past-the-end.kav) | `xs[:n]` gives the first `n` items and `xs[n:]` all but them; with `n` past the end, `xs[:n]` gives every item and `xs[n:]` none. | runs |
| 14.2 | [text-already-wide-enough-is-not-padded.kav](text-already-wide-enough-is-not-padded.kav) | `pad_left` and `pad_right` count characters, take any `Char` as fill, and leave text that is already `width` long as it was. | runs |
| 14.2 | [text-capitalize-changes-only-the-first-character.kav](text-capitalize-changes-only-the-first-character.kav) | `capitalize` puts only the first character in upper case and keeps the rest, where `title` lowers the rest of each word; empty and blank text are handled. | runs |
| 14.2 | [text-counts-characters-in-any-script.kav](text-counts-characters-in-any-script.kav) | Text's `len` counts characters, not bytes, and `upper`, `lower`, `starts_with`, `ends_with`, `repeat` and `is_empty` work on text in any script. | runs |
| 14.2 | [text-lines-drop-crlf-endings.kav](text-lines-drop-crlf-endings.kav) | `lines` gives the lines without their line endings, a Windows `\r\n` ending included. | runs |
| 14.2 | [text-pad-width-over-a-million-panics.kav](text-pad-width-over-a-million-panics.kav) | The `width` of `pad_left` and `pad_right` is at most 1,000,000; a wider pad panics instead of filling memory. | panic |
| 14.2 | [text-positions-past-the-end-are-clamped.kav](text-positions-past-the-end-are-clamped.kav) | A slice clamps positions past the end of the text: `s[:max]` gives at most `max` characters, the whole text when it is shorter. | runs |
| 14.2 | [decimal-round-even-on-negatives-and-ties.kav](decimal-round-even-on-negatives-and-ties.kav) | `d.round_even(places)` rounds a half to the even digit for negative values too, while `round` rounds it away from zero; a `Decimal` with fewer places is given back as it is. | runs |
| 14.2 | [decimal-round-even-to-negative-places-panics.kav](decimal-round-even-to-negative-places-panics.kav) | `d.round_even(places)` with `places` below 0 panics, as `round` does. | panic |
| 14.2, 3.2 | [a-decimals-round-takes-places-by-name.kav](a-decimals-round-takes-places-by-name.kav) | `d.round(places)` and `d.round_even(places)` take `places` by name too. | runs |
| 14.2 | [decimal-round-is-only-for-decimal.kav](decimal-round-is-only-for-decimal.kav) | `round(places)` is a `Decimal` method; a `Float` has none, so calling it is a compile error. | compile error |
| 14.2 | [float-bits-of-infinity-and-nan.kav](float-bits-of-infinity-and-nan.kav) | `bits` gives the IEEE 754 form of infinities too, and `Float.from_bits` gives `NaN` back from a `NaN`'s bits. | runs |
| 14.2 | [float-bits-of-negative-zero.kav](float-bits-of-negative-zero.kav) | `-0.0` is IEEE 754 negative zero, so its `bits` have only the sign bit set, written as a literal or made by negating `0.0`. | runs |
| 14.2 | [float-fract-of-nan-and-infinity-is-nan.kav](float-fract-of-nan-and-infinity-is-nan.kav) | `x.fract()` is `x - math.floor(x)`, so it is `NaN` for `NaN` and for either infinity, and 0.0 for a whole number. | runs |
| 14.2 | [float-from-bits-needs-a-uint64.kav](float-from-bits-needs-a-uint64.kav) | `Float.from_bits(n)` takes a `UInt64`; an `Int` is a compile error, as numbers never convert by themselves. | compile error |
| 14.2 | [float-near-infinity-is-near-only-itself.kav](float-near-infinity-is-near-only-itself.kav) | `x.near(y)` is "equal but for rounding": infinity is near the same infinity, but not the other one and not the largest finite numbers. | runs |
| 14.2 | [group-by-keeps-the-order-first-seen.kav](group-by-keeps-the-order-first-seen.kav) | `group_by(key)` gives the items for each key: keys in the order first seen, items in their order. | runs |
| 14.2 | [count-by-counts-each-key.kav](count-by-counts-each-key.kav) | `count_by(key)` gives how many items have each key, in the order first seen. | runs |
| 14.2 | [sum-per-key-is-group-by-and-map-values.kav](sum-per-key-is-group-by-and-map-values.kav) | a sum per key is `group_by(key).map_values(g => g.sum(f))`. | runs |
| 14.2 | [group-by-keys-compare-as-dict-keys.kav](group-by-keys-compare-as-dict-keys.kav) | grouping keys are compared as a dict compares its keys: `0.0` and `-0.0` are one key, and a tuple groups by several keys at once. | runs |
| 14.2 | [grouping-keys-are-checked.kav](grouping-keys-are-checked.kav) | every key and column is a lambda, so a misspelled field is a compile error. | compile error |
| 14.2 | [fold-goes-through-the-items-in-order.kav](fold-goes-through-the-items-in-order.kav) | `fold(start, f)` gives `f(so_far, item)` for each item in order, of a list, range, set or stream; an `f` that can fail ends it at its first error. | runs |
| 14.2 | [fold-needs-a-start-of-its-results-type.kav](fold-needs-a-start-of-its-results-type.kav) | `fold` takes a start and a function of two that gives the start's type; `reduce` names `fold`. | compile error |
| 14.2 | [set-union-intersection-and-difference.kav](set-union-intersection-and-difference.kav) | `union`, `intersection` and `difference` give a new set with no limit, in the first set's order. | runs |
| 14.2 | [dict-merge-keeps-the-others-values.kav](dict-merge-keeps-the-others-values.kav) | `a.merge(b)` gives a new dict with `b`'s value where both have a key, `a`'s keys first. | runs |
| 14.2 | [dict-map-values-keeps-the-keys.kav](dict-map-values-keeps-the-keys.kav) | `d.map_values(f)` gives the same keys, in their order, each value through `f`. | runs |
| 14.2 | [dict-to-list-gives-the-pairs-in-order.kav](dict-to-list-gives-the-pairs-in-order.kav) | `d.to_list()` gives the keys and values as pairs, in insertion order, so the list's methods apply. | runs |
| 14.2 | [unique-keeps-the-first-of-each.kav](unique-keeps-the-first-of-each.kav) | `unique()` gives each item once, and `unique_by(key)` the first item with each key, in the order first seen. | runs |
| 14.2 | [min-by-and-max-by-give-the-first-on-a-tie.kav](min-by-and-max-by-give-the-first-on-a-tie.kav) | `min_by(f)` and `max_by(f)` give the item whose `f(item)` is smallest or largest, the first one on a tie, and `none` for an empty list. | runs |
| 14.2 | [min-by-needs-an-ordered-key.kav](min-by-needs-an-ordered-key.kav) | `min_by`'s key must have an order, as `sort_by`'s must: a record key is a compile error. | compile error |
| 14.2 | [max-by-puts-nan-last.kav](max-by-puts-nan-last.kav) | `min_by` and `max_by` order keys as `sort` does, `NaN` after every number. | runs |
| 14.2 | [mean-of-whole-numbers-is-a-float.kav](mean-of-whole-numbers-is-a-float.kav) | `mean(f)` gives the average of `f(item)` as a `Float` for whole numbers and `Float`, and `none` for an empty list. | runs |
| 14.2 | [mean-keeps-float32-and-decimal.kav](mean-keeps-float32-and-decimal.kav) | `mean` and `median` give a `Float32` for `Float32` and a `Decimal` for `Decimal`. | runs |
| 14.2, 2.1 | [statistics-of-fixed-places.kav](statistics-of-fixed-places.kav) | `mean` and `median` of `Decimal<digits: d, places: p>` values give a plain `Decimal`, not rounded to `p` places nor held to `d` digits; `var`, `std` and `describe` give `Float`s. | runs |
| 14.2 | [a-decimal-mean-keeps-eighteen-places.kav](a-decimal-mean-keeps-eighteen-places.kav) | The `mean` of `Decimal`s that doesn't end keeps 18 places after the point. | runs |
| 14.2 | [std-of-decimals-rounds-as-float-does.kav](std-of-decimals-rounds-as-float-does.kav) | `std` of any number type gives the `Float` the same numbers as `Float`s give. | runs |
| 14.2 | [mean-of-whole-numbers-is-not-a-whole-number.kav](mean-of-whole-numbers-is-not-a-whole-number.kav) | the mean of whole numbers is a `Float`, so giving it an `Int` is a compile error. | compile error |
| 14.2 | [mean-adds-exactly.kav](mean-adds-exactly.kav) | `mean` adds exactly, with no overflow, and rounds once: the result is the number nearest the true mean. | runs |
| 14.2 | [median-is-halfway-for-an-even-count.kav](median-is-halfway-for-an-even-count.kav) | `median(f)` is the middle value in sorted order, halfway between the two middle ones for an even count, and `none` for an empty list. | runs |
| 14.2 | [var-and-std-divide-by-count-minus-one.kav](var-and-std-divide-by-count-minus-one.kav) | `var(f)` and `std(f)` divide by the count minus 1 unless `correction:` says otherwise; `correction: 0` gives the population form. | runs |
| 14.2 | [var-alone-is-a-lists-method.kav](var-alone-is-a-lists-method.kav) | `items.var(f)` works in a program that uses no other statistics: `var` is a keyword only to catch another language's `var x = …`. | runs |
| 14.2 | [var-needs-more-items-than-correction.kav](var-needs-more-items-than-correction.kav) | `var` and `std` are `none` when the count is not above `correction`. | runs |
| 14.2 | [describe-gives-a-summary.kav](describe-gives-a-summary.kav) | `describe(f)` gives the count, mean, standard deviation, smallest value, quartiles and largest value, quartiles at 0.25, 0.5 and 0.75 of the way through the sorted values. | runs |
| 14.2 | [statistics-never-skip-nan.kav](statistics-never-skip-nan.kav) | a `NaN` makes `mean`, `var` and `std` `NaN`, and `median` sorts it after every number: nothing is skipped. | runs |
| 14.2 | [inner-join-gives-every-matching-pair.kav](inner-join-gives-every-matching-pair.kav) | `inner_join(other, key, other_key, row)` gives `row(a, b)` for every pair with equal keys, in the order of the items, and a match's in the order of `other`. | runs |
| 14.2 | [left-join-keeps-items-that-match-nothing.kav](left-join-keeps-items-that-match-nothing.kav) | `left_join` gives what `inner_join` gives, and `row(a, none)` for each item `a` that matches nothing. | runs |
| 14.2 | [join-keys-are-of-one-type.kav](join-keys-are-of-one-type.kav) | a join's two keys are of one type: an `Int` key and a `String` key are a compile error. | compile error |
| 14.2 | [pivot-groups-by-two-keys.kav](pivot-groups-by-two-keys.kav) | `pivot(row_key, column_key, cell)` gives, for each row key and in it each column key, `cell` of the items with both; a missing cell is read with `??`. | runs |
| 14.2 | [columns-are-picked-out-with-map.kav](columns-are-picked-out-with-map.kav) | picking columns out of a list of records is `map` to an anonymous record. | runs |
| 14.2 | [a-range-groups-and-averages.kav](a-range-groups-and-averages.kav) | a range has the grouping and statistics methods, as it has every method that reads a list. | runs |
| 14.2, 2.1 | [a-groups-sum-fits-its-type.kav](a-groups-sum-fits-its-type.kav) | The sum of a group is checked against its type as a list's sum is: a total with more digits than a `Decimal<digits: 6, places: 2>` holds panics. | panic |
| 14.2 | [float-sums-are-exact-and-rounded-once.kav](float-sums-are-exact-and-rounded-once.kav) | `sum(f)` of floats is the exact sum, rounded once, so it gives the same bits in any order; a set's and a list of records' too. | runs |
| 14.2 | [float-sums-of-nan-infinities-and-zeros.kav](float-sums-of-nan-infinities-and-zeros.kav) | an exact float sum is NaN for a NaN or infinities of both signs, an infinity for one, an infinity when it rounds past the largest value, `-0.0` only when every value is `-0.0`, and `0.0` when empty. | runs |
| 14.2 | [float32-sums-round-once-to-float32.kav](float32-sums-round-once-to-float32.kav) | a `Float32` sum is rounded once, to a `Float32`, never to a `Float` on the way. | runs |
| 14.2 | [on-cores-float-sums-give-the-one-core-bits.kav](on-cores-float-sums-give-the-one-core-bits.kav) | `on cores xs.sum(f)` adds on all cores, each core into an exact sum of its own, merged exactly: the same bits as the sum on one core; a whole-number sum too. | runs |
| 14.2 | [on-cores-sums-of-captures-and-records-give-the-one-core-bits.kav](on-cores-sums-of-captures-and-records-give-the-one-core-bits.kav) | `on cores xs.sum(f)` gives the one-core bits also when the lambda reads floats from outside or the number fields of record items, flat or holding text; the same fields read by index in plain code agree. | runs |
| 14.2 | [a-sum-per-key-is-one-pass.kav](a-sum-per-key-is-one-pass.kav) | `group_by(key).map_values(g => g.sum(f))` on a list or a table is one pass with no groups made: the sums per key, keys in the order first seen, each as `sum` gives it. | runs |
| 14.2 | [a-sum-per-key-overflows-as-sum-does.kav](a-sum-per-key-overflows-as-sum-does.kav) | a whole-number sum per key is checked as `sum` checks it: a running sum that leaves its type panics. | panic |
| 14.2 | [sum-by-names-group-by-and-sum.kav](sum-by-names-group-by-and-sum.kav) | `sum_by` on a list is a compile error that names `group_by(key).map_values(g => g.sum(f))` and `sum(f)`. | compile error |
| 14.2 | [value-counts-names-count-by.kav](value-counts-names-count-by.kav) | `value_counts` on a list is a compile error that names `count_by(key)`. | compile error |
| 14.2 | [distinct-names-unique.kav](distinct-names-unique.kav) | `distinct` and `drop_duplicates` on a list are compile errors that name `unique()` and `unique_by(key)`. | compile error |
| 14.2 | [merge-names-inner-join.kav](merge-names-inner-join.kav) | `merge` on a list is a compile error that names `inner_join` and `left_join`. | compile error |
| 14.2 | [join-given-lambdas-names-inner-join.kav](join-given-lambdas-names-inner-join.kav) | `join` given lambdas joins no text: it is a compile error that names `inner_join`. | compile error |
| 14.2 | [select-names-map.kav](select-names-map.kav) | `select` on a list is a compile error that names `map` to an anonymous record. | compile error |
| 14.2 | [average-names-mean.kav](average-names-mean.kav) | `average` and `avg` on a list are compile errors that name `mean(f)`. | compile error |
| 14.5 | [math-mean-is-a-list-method.kav](math-mean-is-a-list-method.kav) | `math.mean(xs)` is a compile error that names the list method `xs.mean(x => x)`. | compile error |
| 14.9 | [collections-unique-and-counts-are-list-methods.kav](collections-unique-and-counts-are-list-methods.kav) | `collections.unique(items)` and `collections.counts(items)` are compile errors that name the list methods `items.unique()` and `items.count_by(x => x)`. | compile error |
| 14.2 | [float-near-nan-is-near-nothing.kav](float-near-nan-is-near-nothing.kav) | `NaN` is near nothing: not a number, not infinity, not zero, from either side, for `Float32` too. | runs |
| 14.2 | [float-is-nan-finite-and-infinite.kav](float-is-nan-finite-and-infinite.kav) | `is_nan`, `is_finite` and `is_infinite` say whether a float is `NaN`, an ordinary number, or `inf` or `-inf`, for `Float32` too. | runs |
| 14.2 | [list-count-needs-a-bool-test.kav](list-count-needs-a-bool-test.kav) | `items.count(f)` takes an `f` that gives a `Bool`; one that gives a number is a compile error. | compile error |
| 14.2 | [list-index-of-compares-by-value.kav](list-index-of-compares-by-value.kav) | `index_of` finds the first item equal to `x` by value, as `==` compares: records, tuples, text and lists. | runs |
| 14.2 | [list-join-of-empty-and-one-item.kav](list-join-of-empty-and-one-item.kav) | `join` puts `sep` only between items: an empty list gives empty text, one item gives that item, and empty items stay. | runs |
| 14.2 | [list-max-needs-items-with-an-order.kav](list-max-needs-items-with-an-order.kav) | `min` and `max` are for lists of values with an order; a list of records has none, so asking for its largest is a compile error. | compile error |
| 14.2 | [list-min-max-of-text-chars-and-tuples.kav](list-min-max-of-text-chars-and-tuples.kav) | `min` and `max` work on any list of values with an order: text and characters by code point, tuples item by item; an empty list gives `none`. | runs |
| 14.2 | [list-sort-by-puts-nan-keys-last.kav](list-sort-by-puts-nan-keys-last.kav) | In `sort_by`, a `NaN` key sorts after every number, infinity too, so a list with one still sorts. | runs |
| 14.2 | [list-sort-is-not-a-text-method.kav](list-sort-is-not-a-text-method.kav) | List methods are not text methods: `sort` on a `String` is a compile error; sort its `chars()`. | compile error |
| 14.2 | [list-sort-orders-chars-decimals-and-sized-numbers.kav](list-sort-orders-chars-decimals-and-sized-numbers.kav) | `sort` orders characters by code point and numbers by value, for negatives, infinities, sized whole numbers and `Decimal` too. | runs |
| 14.2 | [number-abs-of-the-smallest-int8-panics.kav](number-abs-of-the-smallest-int8-panics.kav) | `abs` of a sized whole number's smallest value doesn't fit in its type, so it panics, as for `Int`. | panic |
| 14.2 | [number-abs-on-every-number-type.kav](number-abs-on-every-number-type.kav) | `abs` gives the absolute value for every number type: sized whole numbers, `Float32` and `Decimal`, keeping the type. | runs |
| 14.2 | [number-pow-and-checked-pow.kav](number-pow-and-checked-pow.kav) | A whole number's `x.pow(n)` is `x ** n`; `x.checked_pow(n)` is `none` where `x ** n` would panic: a result past the type, or a negative `n`. | runs |
| 14.2 | [number-pow-past-its-type-panics.kav](number-pow-past-its-type-panics.kav) | `x.pow(n)` panics when the result doesn't fit `x`'s type, as `x ** n` does. | panic |
| 14.2 | [number-pow-is-for-whole-numbers.kav](number-pow-is-for-whole-numbers.kav) | `x.pow(n)` is a method of whole numbers; a float has `math.pow(x, y)` and `**` instead. | compile error |
| 14.2 | [number-even-odd-and-bit-counts.kav](number-even-odd-and-bit-counts.kav) | Whole numbers have `is_even`, `is_odd`, `count_ones`, `leading_zeros` and `trailing_zeros`, the counts over the type's width in two's complement, the width for 0. | runs |
| 14.2 | [float-abs-clears-the-sign-of-minus-zero.kav](float-abs-clears-the-sign-of-minus-zero.kav) | A float's `abs` clears its sign, so `-0.0` gives `0.0`, as a method and as `math.abs`, for `Float` and `Float32`. | runs |
| 14.2, 2.1 | [bit-counts-of-any-width.kav](bit-counts-of-any-width.kav) | `Int<bits: n>` and `UInt<bits: n>` have `is_even`, `is_odd`, `count_ones`, `leading_zeros` and `trailing_zeros`, the counts over their own width `n`, in two's complement for a negative value. | runs |
| 14.2 | [number-clamp-keeps-both-ends.kav](number-clamp-keeps-both-ends.kav) | `x.clamp(lo, hi)` limits `x` to `lo..=hi`, both ends included, for sized whole numbers and `Decimal` too. | runs |
| 14.2 | [number-div-floor-and-mod-fit-together.kav](number-div-floor-and-mod-fit-together.kav) | For whole numbers, `x.div_floor(n) * n + x.mod(n)` is `x`, and `x.mod(n)` is 0 or has the sign of `n` and is smaller than `n`, sized types included. | runs |
| 14.2 | [number-div-floor-is-only-for-whole-numbers.kav](number-div-floor-is-only-for-whole-numbers.kav) | `div_floor` is for whole numbers; on a `Float` it is a compile error. | compile error |
| 14.2 | [number-text-for-people.kav](number-text-for-people.kav) | `x.text(places:, thousands:)` writes a number of any type with that many digits after the point, rounded as `round` rounds, and a mark between its thousands; a zero has no minus sign. | runs |
| 14.2 | [number-text-places-below-zero-panic.kav](number-text-places-below-zero-panic.kav) | `x.text(places: n)` with `n` below 0 breaks its `require`. | panic |
| 14.2 | [number-text-known-bad-places-is-an-error.kav](number-text-known-bad-places-is-an-error.kav) | A known `places` out of range is a compile error, and `toFixed` and `toLocaleString` name `text`. | compile error |
| 14.2 | [number-near-is-only-for-floats.kav](number-near-is-only-for-floats.kav) | `near` is for floats; on a whole number it is a compile error. | compile error |
| 14.2 | [ring-empty-and-out-of-range-give-none.kav](ring-empty-and-out-of-range-give-none.kav) | An empty ring is empty: `first`, `last` and `get` give `none`, `contains` is false and `to_list` is `[]`; `get` past either end gives `none`. | runs |
| 14.2 | [set-add-needs-the-item-type.kav](set-add-needs-the-item-type.kav) | A set holds values of one type: `add` with a value of another type is a compile error. | compile error |
| 14.2 | [set-readded-value-goes-last.kav](set-readded-value-goes-last.kav) | A set keeps insertion order: adding a value it holds doesn't move it, and a value removed and added again goes last. | runs |
| 14.2 | [text-chars-are-code-points.kav](text-chars-are-code-points.kav) | `chars` gives one `Char` per character as `len` counts them: a combining mark and each part of a joined emoji are characters of their own, and joining them gives the text back. | runs |
| 14.2 | [text-contains-needs-text-or-a-char.kav](text-contains-needs-text-or-a-char.kav) | `contains` looks for a `String` or a `Char`; a number is a compile error. | compile error |
| 14.2 | [text-count-on-empty-text-and-runs.kav](text-count-on-empty-text-and-runs.kav) | `s.count(part)` doesn't count overlaps, and an empty `part` is counted `s.len() + 1` times, once in empty text, characters counted as `len` counts them. | runs |
| 14.2 | [text-index-of-counts-characters.kav](text-index-of-counts-characters.kav) | `index_of` and `last_index_of` give character positions, past emoji and combining marks too, and `none` in empty text. | runs |
| 14.2 | [text-pad-counts-code-points.kav](text-pad-counts-code-points.kav) | `pad_left` and `pad_right` count characters as `len` does, so a combining mark is one character, and the fill may be an emoji. | runs |
| 14.2 | [text-pad-fill-must-be-a-char.kav](text-pad-fill-must-be-a-char.kav) | The `fill` of `pad_left` and `pad_right` is a `Char`; a `String` is a compile error. | compile error |
| 14.2 | [text-pad-left-width-over-a-million-panics.kav](text-pad-left-width-over-a-million-panics.kav) | `pad_left`'s `width` is at most 1,000,000, as `pad_right`'s is; a wider pad panics instead of filling memory. | panic |
| 14.2 | [text-remove-prefix-takes-one-copy.kav](text-remove-prefix-takes-one-copy.kav) | `remove_prefix` and `remove_suffix` take `p` off once; text that doesn't start or end with `p`, or an empty `p`, gives `s` itself. | runs |
| 14.2 | [text-replace-changes-every-match.kav](text-replace-changes-every-match.kav) | `s.replace(old, new)` replaces every `old`, without overlaps, in any script; with no `old` in `s`, it gives `s` as it was. | runs |
| 14.2 | [text-slice-clamps-both-ends.kav](text-slice-clamps-both-ends.kav) | `s[start:end]` clamps both positions to the text, as a list's slice does: a computed start below 0 counts as the start, and an end before the start gives empty text; positions count characters. | runs |
| 14.2 | [text-title-and-words-in-any-script.kav](text-title-and-words-in-any-script.kav) | `words` splits at spaces, tabs and line breaks in text of any script, and `title` capitalizes each such word, accented letters too, keeping what is between them. | runs |
| 14.2 | [text-trim-start-and-end-take-tabs-and-line-breaks.kav](text-trim-start-and-end-take-tabs-and-line-breaks.kav) | `trim_start` and `trim_end` take off spaces, tabs and line breaks (Windows `\r\n` too) at one side only, as `trim` does at both. | runs |
| 14.2 | [text-slices-count-code-points.kav](text-slices-count-code-points.kav) | `s[:max]` keeps at most `max` characters as `len` counts them: whole emoji, and a combining mark apart from its letter. | runs |
| 14.2 | [text-upper-is-not-a-number-method.kav](text-upper-is-not-a-number-method.kav) | Text methods are not number methods: `upper` on an `Int` is a compile error. | compile error |
| 14.2 | [min-max-and-clamp-give-nan-for-nan.kav](min-max-and-clamp-give-nan-for-nan.kav) | `min`, `max` and `clamp` give `NaN` when any value is `NaN`, on either side. | runs |
| 14.2 | [clamp-with-lo-above-hi-panics.kav](clamp-with-lo-above-hi-panics.kav) | `x.clamp(lo, hi)` with `lo` above `hi` breaks its contract: a panic. | panic |
| 14.2, 7.7 | [clamp-with-known-bounds-the-wrong-way-is-an-error.kav](clamp-with-known-bounds-the-wrong-way-is-an-error.kav) | `x.clamp(lo, hi)` with known bounds, `lo` above `hi`, always breaks its contract, so it is a compile error. | compile error |
| 14.4, 7.7 | [a-known-duration-product-past-the-range-is-an-error.kav](a-known-duration-product-past-the-range-is-an-error.kav) | A `Duration` operator on known values that breaks the operator method's `require` is a compile error: `1.seconds * 1_000_000_000_001` goes past 10^15 ms. | compile error |
| 14.2 | [mod-of-the-smallest-int-by-minus-one-is-zero.kav](mod-of-the-smallest-int-by-minus-one-is-zero.kav) | `Int.MIN.mod(-1)` is 0, as `Int.MIN % -1` is; `div_floor` of them overflows. | runs |
| 14.3 | [files-read-and-write.kav](files-read-and-write.kav) | std.fs reads, writes, appends, lists and removes files. | runs |
| 14.3 | [files-are-written-piece-by-piece.kav](files-are-written-piece-by-piece.kav) | `fs.create_writer` writes a file as its pieces come; `finish` gives the bytes written, a writer let go unfinished deletes its file, and `write` after `finish` fails. | runs |
| 14.3 | [missing-files-are-errors.kav](missing-files-are-errors.kav) | A file operation that fails returns an error value, not a crash: an `FsError`. | runs |
| 14.3 | [files-hold-bytes.kav](files-hold-bytes.kav) | `fs.write_bytes` writes any bytes atomically; `fs.read_bytes` reads them back. | runs |
| 14.3 | [files-are-read-as-the-loop-goes.kav](files-are-read-as-the-loop-goes.kav) | `fs.lines` and `fs.chunks` read a file as the loop goes; opening a missing file is an `FsError`. | runs |
| 2.13, 14.3 | [big-chunks-read-as-numbers.kav](big-chunks-read-as-numbers.kav) | `as_list` on a big chunk of a file gives its numbers, whether or not anything else holds the chunk, and a chunk read again keeps its bytes. | runs |
| 14.3 | [big-chunks-read-the-whole-file-in-order.kav](big-chunks-read-the-whole-file-in-order.kav) | Pieces of 1 MB or more come as any others do, and the file can go when the loop stops early. | runs |
| 14.3 | [read-errors-go-to-the-loop-header.kav](read-errors-go-to-the-loop-header.kav) | A read that fails during a loop over `fs.lines` goes to the header's `try` (the error is returned) or `catch` (its handler runs). | runs |
| 14.3, 10.2 | [fs-errors-can-be-matched.kav](fs-errors-can-be-matched.kav) | An `FsError` is a union that code can `match` on, naming its variants through the module (`fs.NotFound`) or alone. | runs |
| 14.3 | [durable-writes-force-the-disk.kav](durable-writes-force-the-disk.kav) | `fs.write_durable` replaces the file atomically and forces it to the disk; file scopes hold for it. | runs |
| 14.3 | [fs-info-and-permissions.kav](fs-info-and-permissions.kav) | `fs.info` gives a path's kind, size and permissions; `set_read_only` and `set_permissions` change them; `copy`, `rename` and `remove_all` move and delete; a mode past `0o7777` fails. | runs |
| 14.3 | [watching-files-needs-fs-read.kav](watching-files-needs-fs-read.kav) | Watching files needs `Fs.read`. | compile error |
| 14.3 | [fs-a-folder-is-not-a-file.kav](fs-a-folder-is-not-a-file.kav) | a folder where a file is expected is an `FsError`: reading it, writing over it, or listing a file as a folder fails, and nothing changes. | runs |
| 14.3 | [fs-a-kept-reader-panics-on-a-bad-read.kav](fs-a-kept-reader-panics-on-a-bad-read.kav) | a `Lines` reader kept in a variable and looped over later has no loop header to send an error to, so a failed read is a panic. | panic |
| 14.3 | [fs-append-creates-a-missing-file.kav](fs-append-creates-a-missing-file.kav) | `fs.append_text` adds to the end of a file, creating it when it is missing. | runs |
| 14.3 | [fs-copy-all-copies-links-as-links.kav](fs-copy-all-copies-links-as-links.kav) | `fs.copy_all` copies a link as a link that points where the first one points, never followed. | runs |
| 14.3 | [fs-copy-all-merges-a-folder-into-its-target.kav](fs-copy-all-merges-a-folder-into-its-target.kav) | `fs.copy_all` copies a folder with its files and folders, making what is missing at `to`, replacing files there and keeping the others; of a file, it copies the file. | runs |
| 14.3 | [fs-copy-all-refuses-a-copy-into-itself.kav](fs-copy-all-refuses-a-copy-into-itself.kav) | `fs.copy_all` of a folder into a folder inside it fails with `Failed(from, …)` before anything is copied. | runs |
| 14.3 | [fs-copy-all-refuses-to-write-into-its-source.kav](fs-copy-all-refuses-to-write-into-its-source.kav) | `fs.copy_all` of a folder to one around it fails with `Failed(from, …)` before anything is copied when the copy would go over the folder itself. | runs |
| 14.3 | [fs-copy-to-a-link-replaces-the-file-it-leads-to.kav](fs-copy-to-a-link-replaces-the-file-it-leads-to.kav) | `fs.copy` to a link keeps the link and replaces the file it leads to. | runs |
| 14.3 | [fs-copy-all-of-a-link-onto-itself-keeps-it.kav](fs-copy-all-of-a-link-onto-itself-keeps-it.kav) | `fs.copy_all` of a link onto itself, or over the file it leads to, fails with `Failed(from, …)` and keeps both. | runs |
| 14.3 | [fs-copy-onto-itself-fails-and-keeps-the-file.kav](fs-copy-onto-itself-fails-and-keeps-the-file.kav) | `fs.copy` and `fs.copy_all` of a file onto itself, in any spelling of its path, fail with `Failed(from, …)` and keep the file. | runs |
| 14.3 | [fs-create-dir-makes-missing-parents.kav](fs-create-dir-makes-missing-parents.kav) | `fs.create_dir` creates a folder and every missing parent on the way to it. | runs |
| 14.3, 14.4 | [fs-info-gives-size-and-a-recent-moment.kav](fs-info-gives-size-and-a-recent-moment.kav) | `fs.info` gives a file's size in bytes and `modified_ms`, a moment (14.4) of its last change. | runs |
| 14.3 | [fs-list-gives-sorted-names.kav](fs-list-gives-sorted-names.kav) | `fs.list` gives the names in a folder, files and folders alike, sorted; a missing folder is `NotFound`. | runs |
| 14.3, 2.13 | [fs-map-gives-the-file-as-bytes.kav](fs-map-gives-the-file-as-bytes.kav) | `fs.map(path)` gives the file's contents as ordinary `Bytes`, and an empty file gives empty `Bytes`. | runs |
| 14.3 | [fs-map-of-a-missing-file-or-folder-fails.kav](fs-map-of-a-missing-file-or-folder-fails.kav) | `fs.map` of a missing file fails with `NotFound`, and of a folder with `IsFolder`. | runs |
| 14.3, 2.13 | [fs-map-text-is-checked-utf8.kav](fs-map-text-is-checked-utf8.kav) | `text()` of mapped `Bytes` gives the text when the bytes are UTF-8, and `none` when they are not, for the whole and for a range. | runs |
| 14.3, 2.19 | [fs-map-maps-part-of-a-file.kav](fs-map-maps-part-of-a-file.kav) | `fs.map(path, at:, len:)` maps the `len` bytes from byte `at`, or from `at` to the end, clamped to the file as a slice is: a part past the end is shorter or empty, never an error. | runs |
| 14.3 | [fs-missing-paths-are-not-found.kav](fs-missing-paths-are-not-found.kav) | a file operation on a path with nothing there fails with `NotFound(path)`, and `fs.exists` gives `false`. | runs |
| 14.3 | [fs-open-of-a-missing-file-or-folder-fails.kav](fs-open-of-a-missing-file-or-folder-fails.kav) | `fs.open` of a missing file fails with `NotFound`, and of a folder with `IsFolder`. | runs |
| 14.3, 8.1 | [fs-open-needs-fs-read.kav](fs-open-needs-fs-read.kav) | `fs.open` reads files, so it needs `Fs.read` (or `Fs`): a function whose `uses` clause doesn't list it can't call it. | compile error |
| 14.3, 8.1 | [fs-open-stays-inside-its-folder.kav](fs-open-stays-inside-its-folder.kav) | with `uses Fs("folder")`, `fs.open` refuses a path outside the folder with `Denied(path)`, and opens one inside. | runs |
| 14.3, 11.5 | [fs-read-at-and-map-use-the-fake-disk-under-test.kav](fs-read-at-and-map-use-the-fake-disk-under-test.kav) | under `kavach test`, `fs.open`'s reads and `fs.map`'s parts come from the fake file system, clamped as on a real one. | tests pass |
| 14.3, 2.19 | [fs-read-at-reads-any-part.kav](fs-read-at-reads-any-part.kav) | `f.read_at(offset, n)` of a file from `fs.open` gives the bytes `offset..offset + n`, in any order, clamped to the file as a slice is; with `from_end: true` the offset counts back from the end, and `size()` is the file's size. | runs |
| 14.3 | [fs-read-at-sees-a-shorter-file.kav](fs-read-at-sees-a-shorter-file.kav) | a `FileReader` reads the file as it is when it reads: once the file is written shorter, the same read gives fewer bytes, not an error, and `size()` is the new size. | runs |
| 14.3 | [fs-read-text-refuses-text-that-is-not-utf8.kav](fs-read-text-refuses-text-that-is-not-utf8.kav) | `fs.read_text` reads only UTF-8: a file with other bytes is `FsError.NotText`, not text with holes; `fs.read_bytes` still reads it. | runs |
| 14.3 | [fs-errors-name-folders.kav](fs-errors-name-folders.kav) | Reading a folder as a file is `FsError.IsFolder`; removing a folder that isn't empty is `FsError.NotEmpty`. | runs |
| 14.3, 8.1 | [fs-reading-needs-only-fs-read.kav](fs-reading-needs-only-fs-read.kav) | reading calls (`read_text`, `read_bytes`, `map`, `lines`, `chunks`, `exists`, `list`, `info`, `watch`) need only `Fs.read`. | runs |
| 14.3 | [fs-remove-refuses-a-folder-with-files.kav](fs-remove-refuses-a-folder-with-files.kav) | `fs.remove` deletes a file or an empty folder; a folder with files in it is an `FsError` and stays, and a missing path is `NotFound`. | runs |
| 14.3 | [fs-rename-and-copy-replace-the-target.kav](fs-rename-and-copy-replace-the-target.kav) | `fs.rename` moves a file or a folder and `fs.copy` copies a file; a file already at `to` is replaced. | runs |
| 14.3 | [fs-errors-name-the-path-that-caused-them.kav](fs-errors-name-the-path-that-caused-them.kav) | An `FsError` of `fs.rename`, `fs.copy`, `fs.copy_all` or `fs.symlink` names the path that caused it: the new one when its folder is missing, it is read-only, a file or a link is there, else the old one. | runs |
| 14.3 | [fs-errors-name-the-folder-in-the-way.kav](fs-errors-name-the-folder-in-the-way.kav) | A folder in the way of `fs.rename`, `fs.copy` or `fs.copy_all` is the one the error names, `IsFolder` or `NotEmpty`, also further in. | runs |
| 14.3 | [fs-rename-of-a-file-onto-a-folder-is-isfolder.kav](fs-rename-of-a-file-onto-a-folder-is-isfolder.kav) | `fs.rename`, `fs.copy` and `fs.copy_all` of a file onto a folder fail with `IsFolder` on every system, and nothing changes. | runs |
| 14.3 | [fs-rename-of-a-folder-onto-a-file-fails.kav](fs-rename-of-a-folder-onto-a-file-fails.kav) | `fs.rename` of a folder onto a file fails with `Failed(to, …)` on every system, and both stay as they were. | runs |
| 14.3 | [fs-rename-onto-itself-fails-and-keeps-it.kav](fs-rename-onto-itself-fails-and-keeps-it.kav) | `fs.rename` of a file or folder onto itself, or of a folder into itself, fails with `Failed(from, …)` and keeps it. | runs |
| 14.3 | [fs-set-owner-keeps-what-is-left-out.kav](fs-set-owner-keeps-what-is-left-out.kav) | `fs.set_owner` changes only the ids it is given: with none it does nothing, and the file's own owner and group can be given back to it. | runs |
| 14.3, 8.1 | [fs-set-owner-needs-fs-write.kav](fs-set-owner-needs-fs-write.kav) | `fs.set_owner` changes files, so it needs `Fs.write`: a function with only `Fs.read` can't call it. | compile error |
| 14.3 | [fs-set-owner-refuses-ids-below-zero.kav](fs-set-owner-refuses-ids-below-zero.kav) | `fs.set_owner` with an id below 0 fails with `Failed(path, …)`. | runs |
| 14.3 | [fs-symlinks-are-relative-to-their-folder.kav](fs-symlinks-are-relative-to-their-folder.kav) | `fs.symlink` keeps a relative target relative to the link's folder, and `fs.info` describes the link itself; where links aren't allowed it fails with `Denied`. | runs |
| 14.3 | [fs-watch-a-missing-path-is-not-found.kav](fs-watch-a-missing-path-is-not-found.kav) | `fs.watch` fails with `NotFound` when nothing is at the path; a new watcher's `poll()` is empty, and after `close()` `next()` gives `none`. | runs |
| 14.3 | [fs-watch-hears-a-removed-file.kav](fs-watch-hears-a-removed-file.kav) | a watcher on a folder hears changes under it: `poll()` gives each changed path once, written under the watched path, with the kind of its last change, so a removed file is `Removed`. | runs |
| 14.3, 11.5 | [fs-watch-sees-no-changes-under-test.kav](fs-watch-sees-no-changes-under-test.kav) | under `kavach test`, a watcher watches the fake file system and sees no changes: `poll()` is empty and `next()` gives `none` at once. | tests pass |
| 14.3 | [fs-write-text-replaces-the-whole-file.kav](fs-write-text-replaces-the-whole-file.kav) | `fs.write_text` and `fs.write_bytes` replace the whole file: a shorter text leaves nothing of the longer one, and no temporary file stays behind. | runs |
| 14.3 | [fs-writes-cut-short-are-cleaned-up.kav](fs-writes-cut-short-are-cleaned-up.kav) | The first whole-file write into a folder in a run removes the temporary files that writes cut short left there, and no other file. | runs |
| 14.3 | [fs-writer-empties-a-file-already-there.kav](fs-writer-empties-a-file-already-there.kav) | `fs.create_writer` gives a new, empty file: one already at the path is emptied before the writes, and `finish` counts only the new bytes. | runs |
| 14.3, 2.22 | [fs-lines-sliced-where-the-file-is-opened.kav](fs-lines-sliced-where-the-file-is-opened.kav) | A slice of `fs.lines` in the statement that opens the file sends a failed open to its `try` or `catch`, and reads no further than its end. | runs |
| 14.3, 8.1 | [fs-writer-needs-fs-write.kav](fs-writer-needs-fs-write.kav) | `fs.create_writer` changes files, so it needs `Fs.write`: a function with only `Fs.read` can't call it. | compile error |
| 14.3, 8.1 | [fs-writer-stays-inside-its-folder.kav](fs-writer-stays-inside-its-folder.kav) | with `uses Fs("folder")`, `fs.create_writer` refuses a path outside the folder with `Denied(path)` and makes no file. | runs |
| 14.4 | [clocks-move-forward.kav](clocks-move-forward.kav) | time.monotonic_ms never goes back, and time.sleep_ms waits. | runs |
| 14.4 | [tests-freeze-the-clock.kav](tests-freeze-the-clock.kav) | A `test` block freezes the clock with `time.freeze`; `sleep` moves it on at once. | kavach test |
| 14.4 | [freeze-is-only-for-tests.kav](freeze-is-only-for-tests.kav) | `time.freeze` outside a `test` block is a compile error. | compile error |
| 14.4 | [intervals-count-rounds.kav](intervals-count-rounds.kav) | A for loop over time.every_ms counts rounds, each starting ms after the one before. | runs |
| 14.4 | [durations-are-written-with-units.kav](durations-are-written-with-units.kav) | A whole number followed by `ms`, `seconds`, `minutes`, `hours` or `days` is a `Duration`; `time.sleep` and `time.every` take one. | runs |
| 14.4 | [durations-have-no-months.kav](durations-have-no-months.kav) | A whole number takes only the units of a `Duration`: `2.months` is a compile error, since a month has no fixed length. | compile error |
| 14.4 | [durations-too-long-for-an-int-are-compile-errors.kav](durations-too-long-for-an-int-are-compile-errors.kav) | A `Duration` unit of a number known while compiling, whose milliseconds don't fit in an `Int`, always fails, so it is a compile error. | compile error |
| 14.4 | [timers-call-a-function-later.kav](timers-call-a-function-later.kav) | `time.after(d, f)` is a task that calls `f` after `d`, cancelled when the function that made it returns. | runs |
| 14.4 | [time-monotonic-ns-never-goes-back.kav](time-monotonic-ns-never-goes-back.kav) | `time.monotonic_ns()` never goes back, and counts at least the nanoseconds a `time.sleep_ns` it times waited. | runs |
| 14.4 | [zones-show-local-time.kav](zones-show-local-time.kav) | A `Zone` from `time.zone(name)` gives the date and time its clocks show at a moment, daylight saving time included. | runs |
| 14.4 | [zones-move-a-skipped-time-later.kav](zones-move-a-skipped-time-later.kav) | A time of day the clocks skipped when daylight saving time began moves later by the gap, as RFC 5545 does; `resolve` gives both moments. | runs |
| 14.4 | [zones-take-a-repeated-time-earlier.kav](zones-take-a-repeated-time-earlier.kav) | A time of day the clocks showed twice when daylight saving time ended is its earlier moment, as RFC 5545 does; `resolve` gives both. | runs |
| 14.4 | [zones-unknown-name-fails.kav](zones-unknown-name-fails.kav) | `time.zone(name)` fails with `UnknownZone(name)` for a name the IANA database doesn't have. | runs |
| 14.4 | [zones-can-be-fixed-offsets.kav](zones-can-be-fixed-offsets.kav) | `time.zone` also takes a fixed offset from UTC; one that can't be fails with `UnknownZone`. | runs |
| 14.4 | [zones-write-moments-with-their-offset.kav](zones-write-moments-with-their-offset.kav) | `z.iso(ms)` writes a moment with its offset, and `parse_moment` reads it back. | runs |
| 14.4 | [zones-utc-needs-no-database.kav](zones-utc-needs-no-database.kav) | `UTC` and `Etc/UTC` need no zone database: they are offset zero on every machine, even one without tzdata. | runs |
| 14.4 | [times-are-read-from-text.kav](times-are-read-from-text.kav) | `parse_time` and `parse_datetime` read what `iso` writes; anything else fails with `Invalid`. | runs |
| 14.4 | [moments-are-read-only-with-an-offset.kav](moments-are-read-only-with-an-offset.kav) | `parse_moment` needs `Z` or an offset: a time with no zone is no moment. | runs |
| 14.4 | [time-patterns-write-dates-and-times.kav](time-patterns-write-dates-and-times.kav) | `format` writes a `Date`, `Time` or `DateTime` as a pattern says: its letters are fields, with English names, and other text, or text in quotes, is written as it is. | runs |
| 14.4 | [time-patterns-read-what-they-write.kav](time-patterns-read-what-they-write.kav) | `parse_date`, `parse_time` and `parse_datetime` with a pattern read what `format` writes with it, and fail with `Invalid(text)` for anything else. | runs |
| 14.4 | [time-patterns-refuse-swapped-minutes-and-months.kav](time-patterns-refuse-swapped-minutes-and-months.kav) | A pattern with minutes (`mm`) but no hour breaks `format`'s `require`, a panic. | panic |
| 14.4 | [time-patterns-have-only-their-fields.kav](time-patterns-have-only-their-fields.kav) | Only the letters of the pattern table are fields: `yyyy`, `dd` or `YY` breaks `format`'s `require`, a panic. | panic |
| 14.4 | [time-patterns-twelve-hours-need-am-or-pm.kav](time-patterns-twelve-hours-need-am-or-pm.kav) | A 12-hour clock (`h`, `hh`) in a pattern needs `A`, AM or PM. | panic |
| 14.4 | [time-patterns-write-and-read-offsets.kav](time-patterns-write-and-read-offsets.kav) | `Z` and `ZZ` write a moment's offset in `z.format` (`+05:30`, `+0530`), and `parse_moment` with the pattern reads the moment back in one step. | runs |
| 14.4 | [time-patterns-offsets-are-only-for-moments.kav](time-patterns-offsets-are-only-for-moments.kav) | `Z` or `ZZ` in a `DateTime`'s pattern breaks `format`'s `require`, a panic: only a moment has an offset. | panic |
| 14.4 | [dates-follow-the-gregorian-calendar.kav](dates-follow-the-gregorian-calendar.kav) | Dates follow the Gregorian calendar with months 1 to 12; adding a month keeps the day or gives the month's last; a moment becomes a `DateTime` in UTC. | runs |
| 14.4, 8.1 | [reading-the-clock-needs-no-capability.kav](reading-the-clock-needs-no-capability.kav) | Reading the clock needs no capability, even in a `pub` function. | runs |
| 14.4 | [contracts-cannot-read-the-clock.kav](contracts-cannot-read-the-clock.kav) | A contract may not read the clock. | compile error |
| 14.4 | [impossible-dates-cannot-be-made.kav](impossible-dates-cannot-be-made.kav) | A `Date` that can't exist breaks its invariant. | panic |
| 14.4 | [durations-add-and-compare.kav](durations-add-and-compare.kav) | `Duration` is `Add`, `Sub`, `Mul<Int>` and `Comparable`. | runs |
| 14.4 | [time-today-is-the-local-date.kav](time-today-is-the-local-date.kav) | `time.today()` is the date the clocks in the machine's zone show, and `time.now()` is in UTC; a test gives its clock a zone with `time.freeze(ms, zone: z)`. | test passes |
| 14.4 | [a-frozen-clock-gives-today-and-now.kav](a-frozen-clock-gives-today-and-now.kav) | On a frozen clock, `time.today()` and `time.now()` give the frozen moment's date and time in UTC, and `sleep` moves them on. | tests pass |
| 14.4, 5.6 | [a-unit-too-large-overflows.kav](a-unit-too-large-overflows.kav) | A whole number too large for its unit overflows like any `Int` arithmetic, so it panics. | panic |
| 14.4 | [dates-move-across-months-and-years.kav](dates-move-across-months-and-years.kav) | `add_days` and `add_months` move across months and years, back for a negative `n`, a month too short giving its last day; `days_until` is negative when the other date comes first. | runs |
| 14.4 | [dates-read-expanded-years.kav](dates-read-expanded-years.kav) | A year before 0 or after 9999 is read as `iso` writes it, with a sign or more digits, as ISO 8601's expanded years are. | runs |
| 14.4 | [durations-stay-within-their-range.kav](durations-stay-within-their-range.kav) | `Duration`'s `require`s keep a product within ±10^15 ms, so scaling a duration past that is a contract failure, not an overflow. | panic |
| 14.4 | [freeze-is-not-for-helpers-of-tests.kav](freeze-is-not-for-helpers-of-tests.kav) | `time.freeze` is only directly in a `test` block: in a function a test calls, it is a compile error. | compile error |
| 14.4, 1.6 | [freeze-is-not-for-a-function-named-test.kav](freeze-is-not-for-a-function-named-test.kav) | `time.freeze` is only directly in a `test` block: in a function named `test`, it is a compile error. | compile error |
| 14.4 | [leap-years-and-month-lengths.kav](leap-years-and-month-lengths.kav) | `time.is_leap_year` and `time.days_in_month` follow the Gregorian calendar: every fourth year is a leap year, but not a century unless it divides by 400. | runs |
| 14.4 | [days-in-month-requires-a-month.kav](days-in-month-requires-a-month.kav) | `time.days_in_month` requires a month from 1 to 12: month 13 worked out while running is a contract panic. | panic |
| 14.4 | [every-and-after-move-a-frozen-clock-on.kav](every-and-after-move-a-frozen-clock-on.kav) | On a frozen clock, each round of `every` and the wait of `after` move the clock on at once. | test pass |
| 14.4 | [months-start-at-one.kav](months-start-at-one.kav) | Months are 1 to 12, never from 0: a `Date` with month 0 can't exist, so making one breaks its invariant. | panic |
| 14.4 | [parse-date-refuses-anything-else.kav](parse-date-refuses-anything-else.kav) | `time.parse_date` fails with `Invalid(text)` for anything but a date as `iso` writes it: other separators, missing digits, extra text, an impossible day. | runs |
| 14.4 | [times-as-text-have-exactly-the-digits-shown.kav](times-as-text-have-exactly-the-digits-shown.kav) | Times as text have exactly the digits shown, and a fraction of a second at least one digit; anything else fails with `Invalid`. | runs |
| 14.4 | [utc-moments-round-trip.kav](utc-moments-round-trip.kav) | `time.utc(ms)` gives the `DateTime` a moment is in UTC, with its milliseconds, and `dt.utc_ms()` gives the moment back, before 1970 too. | runs |
| 14.4, 8.1 | [waiting-needs-the-clock-capability.kav](waiting-needs-the-clock-capability.kav) | Waiting (`sleep`, `every`, `after`) needs the `Clock` capability, where reading the clock doesn't. | compile error |
| 14.4 | [zone-offset-is-only-for-named-zones.kav](zone-offset-is-only-for-named-zones.kav) | `time.zone_offset(name, ms)` gives a named zone's offset in seconds, and `none` for any other name, a fixed offset too. | runs |
| 14.4 | [periods-read-and-write-iso-text.kav](periods-read-and-write-iso-text.kav) | `time.parse_period` reads ISO 8601 text, weeks and signs too, and `iso()` writes it back in its one form, `PT0S` for nothing. | runs |
| 14.4 | [periods-refuse-anything-else.kav](periods-refuse-anything-else.kav) | `time.parse_period` fails with `Invalid(text)` for anything but a period as ISO 8601 writes it, or one past its limits. | runs |
| 14.4 | [periods-equal-by-their-parts.kav](periods-equal-by-their-parts.kav) | Two periods are equal when their months, days and durations are: a year is twelve months, a day is not 24 hours. | runs |
| 14.4 | [periods-add-months-then-days-then-the-duration.kav](periods-add-months-then-days-then-the-duration.kav) | Adding a period to a `Date` or a `DateTime` moves it by the months, then the days, then the duration. | runs |
| 14.4 | [periods-with-a-duration-do-not-add-to-dates.kav](periods-with-a-duration-do-not-add-to-dates.kav) | Adding a period with a duration to a `Date` breaks the `require` of `+`. | panic |
| 14.4 | [periods-in-a-zone-follow-its-calendar.kav](periods-in-a-zone-follow-its-calendar.kav) | `z.add(ms, p)` moves the months and days on the zone's calendar and the duration as time that passes. | runs |
| 14.4 | [periods-are-iso-text-in-json.kav](periods-are-iso-text-in-json.kav) | A `Period` is its ISO 8601 text in JSON; other text is a problem; its schema has format `duration`. | runs |
| 14.4 | [time-local-zone-is-a-known-zone.kav](time-local-zone-is-a-known-zone.kav) | `time.local_zone()` needs no capability and gives a zone the database has: the machine's, or `UTC`. | runs |
| 14.4, 11.5, 11.8 | [time-local-zone-is-utc-on-a-test-clock.kav](time-local-zone-is-utc-on-a-test-clock.kav) | On a test's frozen or fake clock, `time.local_zone()` is `UTC`, whatever the machine is set to. | tests pass |
| 14.4 | [a-duration-is-a-whole-number-of-a-unit.kav](a-duration-is-a-whole-number-of-a-unit.kav) | A `Duration` is a whole number of a unit: a fraction before one is a compile error that names a smaller unit. | compile error |
| 14.5 | [math-functions.kav](math-functions.kav) | std.math has sqrt, pow, floor, ceil, round, pi and e. | runs |
| 14.5 | [math-angles-exp-and-ln.kav](math-angles-exp-and-ln.kav) | `std.math` has `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp` and `ln`, for `Float` and `Float32`. | runs |
| 14.5 | [math-roots-logs-and-gamma.kav](math-roots-logs-and-gamma.kav) | `std.math` has `log10`, `cbrt`, `hypot`, `remainder`, `erfc` and `lgamma`; `remainder` rounds to even at a tie. | runs |
| 14.5 | [math-module.kav](math-module.kav) | `std.math` has the runtime's `sqrt` and `pi` and, written in Kavach, `gcd`, `lcm`, `factorial` and `is_prime`. | runs |
| 14.5 | [math-atan2-covers-every-quarter.kav](math-atan2-covers-every-quarter.kav) | `math.atan2(y, x)` is the angle of the point `(x, y)`, from -π to π, in each of the four quarters. | runs |
| 14.5 | [math-constants-are-full-precision-floats.kav](math-constants-are-full-precision-floats.kav) | `math.pi` and `math.e` are `Float` constants, the nearest `Float` to each number. | runs |
| 14.5 | [math-erfc-is-exact-far-out.kav](math-erfc-is-exact-far-out.kav) | `math.erfc(x)` is `1 - erf(x)`, exact even where `erf(x)` is near 1, so it does not drop to 0. | runs |
| 14.5 | [math-factorial-stops-at-20.kav](math-factorial-stops-at-20.kav) | `math.factorial(n)` is `n!` for `0 <= n <= 20`; 21! doesn't fit in `Int`, so asking for it panics. | panic |
| 14.5 | [math-hypot-does-not-vanish.kav](math-hypot-does-not-vanish.kav) | `math.hypot(x, y)` is the length of `(x, y)` without the squares vanishing on the way: tiny lengths are not 0. | runs |
| 14.5 | [math-lgamma-of-big-and-negative-numbers.kav](math-lgamma-of-big-and-negative-numbers.kav) | `math.lgamma(x)` is the natural logarithm of the absolute value of the gamma function: `ln(n!)` for big `n`, and defined where gamma is negative. | runs |
| 14.5 | [math-is-prime-at-the-edges.kav](math-is-prime-at-the-edges.kav) | `math.is_prime` is false for 0, 1 and negative numbers. | runs |
| 14.5 | [math-out-of-domain-gives-nan.kav](math-out-of-domain-gives-nan.kav) | `asin` and `acos` of a number past -1 to 1, and `ln` of a negative number, are `NaN`; `ln` of 0 is minus infinity. | runs |
| 14.5 | [math-remainder-differs-from-percent.kav](math-remainder-differs-from-percent.kav) | `math.remainder(x, y)` is `x - n * y` with `n` the whole number nearest `x / y`, an even one at a tie; `%` keeps `x`'s sign. | runs |
| 14.5 | [math-round-floor-and-ceil-of-negatives.kav](math-round-floor-and-ceil-of-negatives.kav) | `floor` rounds down, `ceil` up, and `round` to the nearest, a half away from zero; all three are exact. | runs |
| 14.5 | [math-smoothstep-and-mix.kav](math-smoothstep-and-mix.kav) | `math.smoothstep` steps smoothly from 0 to 1 between two edges, `math.mix` gives a point of the way, both for `Float32`; `math.fwidth` is 0 on the CPU. | runs |
| 14.5 | [math-sqrt-and-pow-keep-float32.kav](math-sqrt-and-pow-keep-float32.kav) | `math.sqrt` and `math.pow` of a `Float32` give a `Float32`, worked out as a `Float` and rounded once. | runs |
| 14.5, 14.2 | [math-abs-min-max-clamp-are-the-methods.kav](math-abs-min-max-clamp-are-the-methods.kav) | `math.abs(x)`, `math.min(a, b)`, `math.max(a, b)` and `math.clamp(x, lo, hi)` are the methods `x.abs()`, `a.min(b)`, `a.max(b)` and `x.clamp(lo, hi)`, for every number type, keeping the type. | runs |
| 14.5, 14.2 | [math-abs-of-the-smallest-int8-panics.kav](math-abs-of-the-smallest-int8-panics.kav) | `math.abs(x)` overflows as `x.abs()` does: the smallest `Int8` has no positive value in its type, so it panics. | panic |
| 14.5, 14.2 | [math-clamp-with-lo-above-hi-panics.kav](math-clamp-with-lo-above-hi-panics.kav) | `math.clamp(x, lo, hi)` keeps the contract of `x.clamp(lo, hi)`: `lo` above `hi` panics. | panic |
| 14.5 | [math-min-takes-numbers.kav](math-min-takes-numbers.kav) | `math.min` and the other functions that are number methods take numbers only. | compile error |
| 14.5 | [math-logs-and-exponents.kav](math-logs-and-exponents.kav) | `std.math` has `log2`, `exp2`, `log(x, base)`, `log1p`, `expm1`, `erf` and `gamma`, for `Float` and `Float32`; `log` to base 2 or 10 is `log2` or `log10`. | runs |
| 14.5 | [math-gamma-at-zeros-and-negative-whole-numbers.kav](math-gamma-at-zeros-and-negative-whole-numbers.kav) | `math.gamma` is infinity with the sign of a zero, `NaN` at a negative whole number, and infinity past about 171.6. | runs |
| 14.5 | [math-hyperbolic-functions.kav](math-hyperbolic-functions.kav) | `std.math` has `sinh`, `cosh`, `tanh` and their inverses `asinh`, `acosh` and `atanh`, for `Float` and `Float32`; `acosh` below 1 and `atanh` past -1 to 1 are `NaN`. | runs |
| 14.5 | [math-tau-inf-and-nan.kav](math-tau-inf-and-nan.kav) | `math.tau` is `2 * pi`, `math.inf` is infinity and `math.nan` is `NaN`, all `Float`s. | runs |
| 14.5 | [math-round-to-places.kav](math-round-to-places.kav) | `math.round(x, places)` rounds a float's exact value to `places` digits after the point, a half away from zero, and keeps `Float32`. | runs |
| 14.5 | [math-round-to-negative-places-panics.kav](math-round-to-negative-places-panics.kav) | `math.round(x, places)` with `places` below 0 panics, as `d.round(places)` does. | panic |
| 14.5 | [math-round-half-to-even.kav](math-round-half-to-even.kav) | `math.round(x, even: true)` rounds a half to the even neighbour, of negatives and to places too, and keeps `Float32`; `even: false`, the default, rounds it away from zero. | runs |
| 14.5 | [math-parts-of-a-float.kav](math-parts-of-a-float.kav) | `math.nextafter`, `ulp`, `frexp` and `ldexp` give a float's neighbours, its last place and its parts exactly, for the smallest and largest floats too. | runs |
| 14.5 | [math-names-from-other-languages.kav](math-names-from-other-languages.kav) | A function of another language's `math` that Kavach writes another way is a compile error that names what to write. | compile error |
| 14.5 | [math-trunc-sign-and-copysign.kav](math-trunc-sign-and-copysign.kav) | `math.trunc` drops the digits after the point toward zero; `math.sign` gives -1, 0 or 1 (0 for both zeros, `NaN` for `NaN`); `math.copysign(x, y)` gives `x` with `y`'s sign. | runs |
| 14.5 | [math-fma-rounds-once.kav](math-fma-rounds-once.kav) | `math.fma(a, b, c)` is `a * b + c` rounded once, not twice. | runs |
| 14.5 | [math-fma-of-float32-rounds-once.kav](math-fma-of-float32-rounds-once.kav) | `math.fma(a, b, c)` of `Float32`s is `a * b + c` rounded once to a `Float32`, not first to a `Float`. | runs |
| 14.5 | [math-degrees-and-radians.kav](math-degrees-and-radians.kav) | `math.to_radians` and `math.to_degrees` turn degrees into radians and back, by one multiplication. | runs |
| 14.5 | [math-isqrt-comb-and-perm.kav](math-isqrt-comb-and-perm.kav) | `math.isqrt(n)` is the whole square root; `math.comb(n, k)` and `math.perm(n, k)` count the ways to choose `k` of `n` things without and with their order, 0 when `k` is above `n`. | runs |
| 14.5 | [math-comb-and-perm-past-int-are-none.kav](math-comb-and-perm-past-int-are-none.kav) | `math.comb(n, k)` and `math.perm(n, k)` are `none` when the result doesn't fit in `Int`. | runs |
| 14.5 | [math-isqrt-of-a-negative-number-panics.kav](math-isqrt-of-a-negative-number-panics.kav) | `math.isqrt(n)` takes an `n` not below 0: a negative one breaks its contract, a panic. | panic |
| 14.5, 2.9 | [math-number-functions-take-a-floating-t.kav](math-number-functions-take-a-floating-t.kav) | `math.abs`, `math.min`, `math.max` and `math.clamp` take a `T: Floating`, as the other functions of `std.math` do. | runs |
| 14.6 | [cli-parse-reads-options.kav](cli-parse-reads-options.kav) | cli.parse reads options into a record; fields with defaults are optional. | runs |
| 14.6, 2.1 | [cli-parse-checks-a-limited-number.kav](cli-parse-checks-a-limited-number.kav) | An option whose type is a number with its own limits takes only a number in them; another is a `CliError` that names the type. | runs |
| 14.6, 2.1 | [cli-parse-refuses-a-number-past-its-limits.kav](cli-parse-refuses-a-number-past-its-limits.kav) | An option given a number its type can't hold, as 7 for an `Int<range: 1..=6>`, is a `CliError`: the problem, then the usage. | runs |
| 14.6, 2.1 | [cli-parse-reads-fixed-places.kav](cli-parse-reads-fixed-places.kav) | An option may be a `Decimal<digits: d, places: p>`: it takes a number the type holds with no rounding, `1.50` in one place too. | runs |
| 14.6, 2.1 | [cli-parse-never-rounds-fixed-places.kav](cli-parse-never-rounds-fixed-places.kav) | An option of a `Decimal<digits: d, places: p>` given a number with more places or digits than it holds is a `CliError` that names the type. | runs |
| 14.6 | [cli-parse-reports-missing-options.kav](cli-parse-reports-missing-options.kav) | A field with no default is a required option; cli.parse says which is missing, then the usage. | runs |
| 14.6 | [cli-parse-reads-a-command.kav](cli-parse-reads-a-command.kav) | cli.parse into a union reads the first argument as the command and the rest as its options. | runs |
| 14.6 | [cli-parse-reports-unknown-commands.kav](cli-parse-reports-unknown-commands.kav) | An unknown command is an error: the problem, then the usage of every command. | runs |
| 14.6 | [cli-parse-command-errors-show-its-usage.kav](cli-parse-command-errors-show-its-usage.kav) | A problem with a command's options gives that command's usage. | runs |
| 14.6 | [exit-ends-the-program-while-tasks-wait.kav](exit-ends-the-program-while-tasks-wait.kav) | `cli.exit(code)` ends the program at once with `code`, even while other tasks wait. | runs |
| 14.6 | [io-colors-need-a-terminal.kav](io-colors-need-a-terminal.kav) | `io.colors()` is `false` when standard output is not a terminal. | runs |
| 5.8, 14.6 | [cli-on-stop-needs-no-capability.kav](cli-on-stop-needs-no-capability.kav) | `cli.on_stop(grace)` gives a hold that isn't asked until a stop signal comes; taking and letting go of one needs no capability. | runs |
| 14.6 | [cli-args-are-the-arguments-without-the-name.kav](cli-args-are-the-arguments-without-the-name.kav) | `cli.args()` gives the program's arguments, in order, without the program's own name. | runs |
| 14.6 | [cli-args-need-env.kav](cli-args-need-env.kav) | `cli.args()` reads the process arguments, so it needs `Env`. | compile error |
| 14.6 | [cli-parse-a-command-without-fields-takes-no-options.kav](cli-parse-a-command-without-fields-takes-no-options.kav) | a variant without fields is a command without options: it parses alone, and an option after it is a `CliError`. | runs |
| 14.6 | [cli-parse-a-missing-command-shows-every-command.kav](cli-parse-a-missing-command-shows-every-command.kav) | with no command given, `cli.parse` of a union gives an error whose text is the usage of every command with its options. | runs |
| 14.6 | [cli-parse-fields-are-plain-values.kav](cli-parse-fields-are-plain-values.kav) | an option field may be `String`, a number, `Bool` or an optional of these; `cli.parse` of a record with a list field is refused. | compile error |
| 14.6 | [cli-parse-help-after-a-command-shows-its-usage.kav](cli-parse-help-after-a-command-shows-its-usage.kav) | `--help` after a command gives that command's usage (`usage: tool add-item [options]`), with its own options only. | runs |
| 14.6 | [cli-parse-help-in-place-of-a-command.kav](cli-parse-help-in-place-of-a-command.kav) | `--help` in place of a command gives an error whose text is the usage of every command with its options. | runs |
| 14.6 | [cli-parse-help-lists-every-option.kav](cli-parse-help-lists-every-option.kav) | `--help` makes `cli.parse` give an error whose text is the usage, listing every option with its type and default. | runs |
| 14.6 | [cli-parse-help-shows-a-flags-default.kav](cli-parse-help-shows-a-flags-default.kav) | In the usage, a `Bool` flag shows its default, not its type: `(default false)` when none is written, and a `Bool?` flag `(optional)`. | runs |
| 14.6 | [cli-parse-needs-env.kav](cli-parse-needs-env.kav) | `cli.parse<T>()` reads the arguments, so it needs `Env`. | compile error |
| 14.6 | [cli-parse-options-cant-be-unions.kav](cli-parse-options-cant-be-unions.kav) | commands don't nest: a command's option can't be a union, so `cli.parse` of such a type is refused. | compile error |
| 14.6 | [cli-parse-reads-every-field-kind.kav](cli-parse-reads-every-field-kind.kav) | `cli.parse` reads a field `max_count` as `--max-count`, takes `String`, numbers, `Bool` flags with no value and optionals, and leaves fields not given at their defaults. | runs |
| 14.6 | [cli-parse-refuses-a-bad-value.kav](cli-parse-refuses-a-bad-value.kav) | an option whose value isn't of the field's type is a `CliError`, and the program does not run on with a made-up value. | runs |
| 14.6, 8.7 | [cli-parse-hides-secret-options.kav](cli-parse-hides-secret-options.kav) | A value that doesn't fit a `secret` option is not shown, nor is such an option's default. | runs |
| 14.6 | [cli-parse-refuses-an-option-without-its-value.kav](cli-parse-refuses-an-option-without-its-value.kav) | an option that needs a value but comes last, with none, is a `CliError` naming it. | runs |
| 14.6 | [cli-parse-refuses-an-unknown-option.kav](cli-parse-refuses-an-unknown-option.kav) | an option that is no field of the type is a `CliError` naming it, not silently skipped. | runs |
| 14.6 | [io-input-ends-with-none.kav](io-input-ends-with-none.kav) | at the end of standard input, `io.read_line` and `io.read_hidden` give `none`; `io.write` prints without a line end; `io.is_terminal` is `false` under a test runner. | runs |
| 14.6 | [io-needs-console/](io-needs-console/src/main.kav) | `std.io` reads and writes the console, so it needs `Console` where it isn't a default capability. | compile error |
| 11.8, 14.7 | [test-a-failed-assert-fails-the-test.kav](test-a-failed-assert-fails-the-test.kav) | A `test` block whose `assert` is false fails the test run. | tests fail |
| 14.7 | [test-gen-int-from-above-to-fails.kav](test-gen-int-from-above-to-fails.kav) | `gen.int(from, to)` needs `from` no larger than `to`; a `sample` that asks for an empty range fails the test run. | tests fail |
| 14.7 | [test-gen-int-stays-in-its-range.kav](test-gen-int-stays-in-its-range.kav) | `gen.int(from, to)` gives an `Int` from `from` to `to`, both included, so generated values meet the `ensure`s that count on it. | tests pass |
| 14.7 | [test-gen-pick-from-no-items-fails.kav](test-gen-pick-from-no-items-fails.kav) | `gen.pick(items)` needs at least one item; a `sample` that picks from an empty list fails the test run. | tests fail |
| 14.7 | [test-gen-word-is-lowercase-letters.kav](test-gen-word-is-lowercase-letters.kav) | `gen.word()` gives a word of 1 to 8 lowercase letters; `gen.bool()` gives `true` or `false`; `gen.pick` gives one of its items. | tests pass |
| 14.7, 2.8 | [test-sample-needs-its-sample-method.kav](test-sample-needs-its-sample-method.kav) | `Sample` is an interface with `fn sample(gen: Gen) -> Self`; a type that says it implements `Sample` must have that method. | compile error |
| 14.7 | [close-floats-default-to-near.kav](close-floats-default-to-near.kav) | Without tolerances, `test.is_close` is `near`: one billionth of the larger or `1e-12` for a `Float`, one hundred-thousandth or `1e-6` for a `Float32`. | runs |
| 14.7 | [close-floats-take-rel-and-abs.kav](close-floats-take-rel-and-abs.kav) | `a` and `b` are close when `\|a - b\| <= max(abs, rel * max(\|a\|, \|b\|))`; a tolerance not given keeps its default, and `abs: 0.0` checks by share alone. | runs |
| 14.7 | [close-floats-count-steps.kav](close-floats-count-steps.kav) | With `ulps: n`, floats at most `n` steps apart are close, a step being one float of their type to the next; both zeros are one place. | runs |
| 14.7 | [close-floats-nan-is-close-to-nothing.kav](close-floats-nan-is-close-to-nothing.kav) | `NaN` is close to nothing, not even to `NaN`, whatever the tolerances. | runs |
| 14.7 | [close-floats-infinity-only-itself.kav](close-floats-infinity-only-itself.kav) | An infinity is close only to itself, whatever the tolerances: not to the largest float, one step away. | runs |
| 14.7 | [close-floats-negative-tolerance-panics.kav](close-floats-negative-tolerance-panics.kav) | A `rel` or `abs` below 0, or a `ulps` below 0, breaks `test.is_close`'s contract: a panic. | panic |
| 14.7 | [assert-close-names-both-values.kav](assert-close-names-both-values.kav) | `test.assert_close` fails with a `NotClose` that names both values, their difference and what was allowed. | runs |
| 14.7 | [assert-all-close-names-the-first.kav](assert-all-close-names-the-first.kav) | `test.assert_all_close` fails unless the lists are as long and each item is close to the other's, naming the lengths, or how many items aren't close and the first. | runs |
| 14.7, 11.8 | [assert-close-fails-a-test.kav](assert-close-fails-a-test.kav) | In a `test` block, `try test.assert_close(a, b)` fails the test when `a` and `b` are not close. | tests fail |
| 14.8 | [regex-methods.kav](regex-methods.kav) | A Regex finds, captures, replaces and splits text. | runs |
| 14.8 | [regex-split-of-empty-text-gives-one-empty-part.kav](regex-split-of-empty-text-gives-one-empty-part.kav) | A regex's `split("")` gives `[""]`. | runs |
| 14.8 | [regex-replacement-writes-a-dollar-as-two.kav](regex-replacement-writes-a-dollar-as-two.kav) | In a regex replacement, `$$` writes one `$`. | runs |
| 14.8 | [a-literal-pattern-is-checked-while-compiling.kav](a-literal-pattern-is-checked-while-compiling.kav) | A pattern written as a literal in `regex.new`, or a `const` set to one, is compiled while the program compiles: a bad one is a compile error. | compile error |
| 14.8 | [regex-is-linear-time.kav](regex-is-linear-time.kav) | regex.new matches in time that grows with the text only, whatever the pattern. | runs |
| 14.8 | [lookaround-needs-advanced.kav](lookaround-needs-advanced.kav) | Lookaround and backreferences need regex.advanced. | runs |
| 14.8 | [advanced-regex-gives-up.kav](advanced-regex-gives-up.kav) | An advanced pattern that needs too much work on some text panics instead of hanging. | panic |
| 14.8 | [invalid-patterns-are-errors.kav](invalid-patterns-are-errors.kav) | An invalid pattern worked out while the program runs is an error value, `BadPattern` with the place of its fault, not a crash. | runs |
| 14.8 | [regex-error-is-a-union-to-match.kav](regex-error-is-a-union-to-match.kav) | `RegexError` is a union, `BadPattern(at)`: a pattern from outside that isn't valid is matched as `regex.BadPattern`, with the character position of its fault. | runs |
| 14.8, 3.2 | [regex-replace-takes-its-arguments-by-name.kav](regex-replace-takes-its-arguments-by-name.kav) | A regex's `replace` and `replace_all` take `text` and `new` by name too, in any order after the positional ones. | runs |
| 14.8 | [invalid-patterns-are-errors-in-both-engines.kav](invalid-patterns-are-errors-in-both-engines.kav) | A pattern that isn't valid is an error value from `regex.new` and from `regex.advanced` alike, never a crash. | runs |
| 14.8 | [regex-captures-mark-groups-that-did-not-take-part.kav](regex-captures-mark-groups-that-did-not-take-part.kav) | `captures` gives `none` for a group that didn't take part, and `named_captures` leaves such a group out; both give `none` without a match. | runs |
| 14.8 | [regex-flags-laziness-and-unicode.kav](regex-flags-laziness-and-unicode.kav) | Patterns take the common syntax: `(?i)` ignores case, `*?` and `+?` are lazy, `{2,3}` repeats, and classes such as `\w` cover Unicode letters. | runs |
| 14.8 | [regex-replace-changes-only-the-first-match.kav](regex-replace-changes-only-the-first-match.kav) | `replace` changes only the first match and `replace_all` every one; `$1` inserts a group, and text without a match comes back as it was. | runs |
| 14.8 | [regexes-are-equal-when-their-patterns-are.kav](regexes-are-equal-when-their-patterns-are.kav) | Two `Regex` values are equal when their patterns are, even when the patterns match the same text. | runs |
| 14.8 | [regex-unicode-property-classes.kav](regex-unicode-property-classes.kav) | Both regex engines take Unicode property classes: `\p{L}` any letter, `\p{N}` any number, `\P{L}` anything but a letter. | runs |
| 14.8 | [advanced-regex-splits-like-a-tokenizer.kav](advanced-regex-splits-like-a-tokenizer.kav) | An advanced pattern takes a tokenizer's splitting pattern, with `(?!\S)`, and splits text as that tokenizer does. | runs |
| 14.8 | [advanced-regex-counts-work-per-search.kav](advanced-regex-counts-work-per-search.kav) | An advanced pattern's work is counted for each search on its own, so a pattern that matches everywhere runs over a megabyte of text without giving up. | runs |
| 14.9 | [text-finds-numbers.kav](text-finds-numbers.kav) | `std.text` finds numbers inside other text. | runs |
| 14.9 | [text-finds-a-whole-number-as-a-float.kav](text-finds-a-whole-number-as-a-float.kav) | `text.find_float("3 kg")` is `3.0`. | runs |
| 14.9 | [collections-module.kav](collections-module.kav) | `std.collections` makes chunks, zips two lists and flattens lists. | runs |
| 14.9 | [text-normal-forms.kav](text-normal-forms.kav) | `text.nfc`, `nfd`, `nfkc` and `nfkd` give a text in a Unicode normal form. | runs |
| 14.9 | [chunks-of-size-zero-panics.kav](chunks-of-size-zero-panics.kav) | `collections.chunks` needs a `size` above 0: its contract says so, and a call that breaks it panics. | panic |
| 14.9 | [collections-module-takes-empty-lists.kav](collections-module-takes-empty-lists.kav) | `std.collections` gives empty results for empty input; `zip` stops at the shorter list, and `chunks` makes one short list for fewer items than `size`. | runs |
| 14.9 | [text-finds-numbers-after-any-letter.kav](text-finds-numbers-after-any-letter.kav) | A `-` that follows a letter or digit, in any script, is not a sign; `find_ints` and `find_float` read the numbers on each side of it. | runs |
| 14.9 | [text-finds-the-smallest-int.kav](text-finds-the-smallest-int.kav) | `find_ints` leaves out a number too big for `Int`, either way, but keeps every number that fits, the smallest `Int` too. | runs |
| 14.9 | [text-nfkd-splits-compatibility-characters.kav](text-nfkd-splits-compatibility-characters.kav) | `text.nfkd` splits accents off their letters and turns compatibility characters into plain ones; `nfd` leaves those characters as they are. | runs |
| 14.2 | [negative-counts-count-as-zero.kav](negative-counts-count-as-zero.kav) | A negative count or width counts as 0: `repeat` and `pad_left` don't panic on one, and a slice's computed negative end is before the start. | runs |
| 14.2 | [text-methods-on-empty-text.kav](text-methods-on-empty-text.kav) | `"".lines()` is `[]`; an empty part is found at once: `contains("")` is true, `index_of("")` is 0. | runs |
| 14.2 | [split-on-empty-text-panics.kav](split-on-empty-text-panics.kav) | `s.split("")` panics and says to use `chars()`. | panic |
| 14.2 | [text-split-of-empty-text-gives-one-empty-part.kav](text-split-of-empty-text-gives-one-empty-part.kav) | `"".split(sep)` gives one empty part, `[""]`. | runs |
| 14.2 | [text-lines-adds-no-line-after-a-trailing-break.kav](text-lines-adds-no-line-after-a-trailing-break.kav) | `lines()` adds no empty line after a trailing line break. | runs |
| 14.2 | [text-empty-prefix-and-suffix-always-match.kav](text-empty-prefix-and-suffix-always-match.kav) | `starts_with("")` and `ends_with("")` are `true`. | runs |
| 14.2 | [text-last-index-of-empty-text-is-the-length.kav](text-last-index-of-empty-text-is-the-length.kav) | `last_index_of("")` is the text's length. | runs |
| 14.2 | [replace-of-empty-text-panics.kav](replace-of-empty-text-panics.kav) | `s.replace("", new)` panics, as `split("")` does. | panic |
| 14.2 | [text-methods-take-a-char-as-contains-does.kav](text-methods-take-a-char-as-contains-does.kav) | `starts_with`, `ends_with`, `split`, `remove_prefix` and `remove_suffix` take a `Char`, as `contains` does. | runs |
| 14.2 | [index-of-nan-is-none.kav](index-of-nan-is-none.kav) | `index_of(NaN)` is `none`: a NaN equals nothing. | runs |
| 14.2, 1.8 | [sort-takes-every-ordered-type.kav](sort-takes-every-ordered-type.kav) | `sort`, `sort_by`, `min` and `max` take a list of any type `<` compares: lists, `Bytes` and text views too. | runs |
| 14.2 | [text-search-takes-a-character.kav](text-search-takes-a-character.kav) | A text's `index_of`, `last_index_of` and `count` take a `Char` as they take text. | runs |
| 14.11, 2.12 | [http-read-json-skips-unknown-fields.kav](http-read-json-skips-unknown-fields.kav) | `http.read_json<T>(request)` skips fields `T` doesn't have, as `json.decode` does. | runs |
| 14.2 | [statistics-of-range-values.kav](statistics-of-range-values.kav) | `mean`, `median`, `var`, `std` and `describe` work on values of a range type, whatever numbers it leaves out. | runs |
| 14.11 | [http-read-json-takes-request-by-name.kav](http-read-json-takes-request-by-name.kav) | `http.read_json<T>`'s parameter is named `request`, as 14.11's table names it. | runs |
| 14.2, 4.1 | [a-for-each-lambda-may-end-in-an-if.kav](a-for-each-lambda-may-end-in-an-if.kav) | `for_each` runs its function for what it does, so a lambda given to it may end in an `if` with no `else`. | runs |
| 14.2, 2.7 | [a-list-of-optionals-finds-a-plain-value.kav](a-list-of-optionals-finds-a-plain-value.kav) | `contains` and `index_of` on a list of `T?` take a plain `T` as well as `none`. | runs |
| 14.6 | [cli-parse-a-flag-not-given-is-off.kav](cli-parse-a-flag-not-given-is-off.kav) | A `Bool` field with no default is `false` when its flag isn't given, and a `Bool?` field is a flag that is `none` when it isn't given. | runs |
| 5.8, 14.6 | [cli-on-stop-names-warning-signals.kav](cli-on-stop-names-warning-signals.kav) | `cli.on_stop(grace, also: [StopSignal.Usr1, StopSignal.Usr2])` names more signals that stop the program; naming them asks no stop, and on Windows, which has neither signal, it does nothing. | runs |
| 14.3 | [fs-lines-and-chunks-are-streams.kav](fs-lines-and-chunks-are-streams.kav) | `fs.lines` gives a `Stream<String>` and `fs.chunks` a `Stream<Bytes>`, which a variable or a parameter can hold and which have a list's reading methods. | runs |
| 14.8 | [regex-replace-all-with-groups-is-linear.kav](regex-replace-all-with-groups-is-linear.kav) | `replace_all` builds its result in one walk over the matches, so inserting a group in `with` takes time that grows with the text only, on both engines. | runs |
| 13.6, 14 | [another-librarys-name-says-kavachs.kav](another-librarys-name-says-kavachs.kav) | A name another language's library has is refused, and the error says Kavach's. | compile error |
| 13.6, 14 | [another-librarys-module-says-where.kav](another-librarys-module-says-where.kav) | `use` of a module Kavach doesn't have says where Kavach has the same. | compile error |
| 14.4, 7.7 | [a-date-pattern-with-percents-shows-kavachs.kav](a-date-pattern-with-percents-shows-kavachs.kav) | A date pattern written with `%` is refused, and the error shows one in letters. | compile error |
| 14.11 | [a-response-is-made-with-http-text.kav](a-response-is-made-with-http-text.kav) | A `Response` without its headers is a compile error that names `http.text` and `http.json_response`. | compile error |
| 14.4 | [dates-are-ordered-by-a-key.kav](dates-are-ordered-by-a-key.kav) | A date or a time has no order of its own: each error shows the key that has one. | compile error |
| 14.15 | [shuffle-gives-a-new-list.kav](shuffle-gives-a-new-list.kav) | `random.shuffle(xs)` as a statement is a compile error that shows how to keep the new list. | compile error |
| 14.1, 10.2 | [a-standard-modules-name-needs-no-braces.kav](a-standard-modules-name-needs-no-braces.kav) | `use std.time.Date` brings in one name of a standard module, as `use std.time.{Date}` does, and `as` renames it. | runs |
| 14.1 | [a-runtime-function-is-not-named-alone.kav](a-runtime-function-is-not-named-alone.kav) | A name of a standard module that can't be brought in alone is a compile error at its `use`, with or without braces. | compile error |
| 14.34, 2.1 | [csv-reads-a-big-whole-number.kav](csv-reads-a-big-whole-number.kav) | A table's row may hold a `BigInt`: a CSV file's whole number of any size. | runs |
| 14.2 | [text-writes-a-floats-many-places.kav](text-writes-a-floats-many-places.kav) | `x.text(places: n)` of a float writes up to 1,000,000 places, zeros after its own last digit. | runs |
| 14.14 | [grpc-a-list-of-lists-is-no-field.kav](grpc-a-list-of-lists-is-no-field.kav) | A list of lists has no field in a gRPC message: `encode` panics with the field's name. | panic |
| 14.14 | [grpc-a-number-past-64-bits-is-no-field.kav](grpc-a-number-past-64-bits-is-no-field.kav) | A `BigInt` past 64 bits can't go into a gRPC message: `encode` panics, and never sends 0. | panic |
| 14.14 | [grpc-a-message-is-a-record.kav](grpc-a-message-is-a-record.kav) | A gRPC message is a record: `encode` of a bare number breaks its `require`. | panic |
