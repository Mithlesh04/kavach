# union.all

`Union.all()` gives every variant of an enum (a union whose variants carry no fields), in the order they are written. See spec [2.6](../../../../docs/spec/02-types/06-unions.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-every-variant-in-order](basic-every-variant-in-order.kav) | basic | positive | The list printed |
| n/a | forms | | There is one way to write it: `Type.all()` |
| n/a | layout | | Made by the tool from other cases |
| n/a | inputs | | It takes no argument |
| [conformance: enum-helpers-need-an-enum](../../../conformance/02-types/enum-helpers-need-an-enum.kav) | types | conformance | Refused on a union with fields |
| [nest-count-the-variants](nest-count-the-variants.kav) | nest | positive | Counted in a template |
| [chain-names-joined](chain-names-joined.kav) | chain | positive | Mapped to names and joined |
| [places-module-constant](places-module-constant.kav) | places | positive | In a module constant |
| [conformance: enums-list-name-and-parse](../../../conformance/02-types/enums-list-name-and-parse.kav) | mix | conformance | A `for` over `all()` |
| [mix-dict-of-counts](mix-dict-of-counts.kav) | mix | positive | A dict keyed by the variants, filled in a `for` loop with `??` |
| [mix-filter-with-a-match](mix-filter-with-a-match.kav) | mix | positive | `filter` with a lambda that keeps a local and calls a `match` |
| [mix-generic-bound](mix-generic-bound.kav) | mix | positive | Passed to a generic function bound by an interface the enum implements with `extend` |
| [edges-values-keep-written-order](edges-values-keep-written-order.kav) | edges | positive | Written order, not value order |
| [conformance: a-types-own-enum-helper-is-used](../../../conformance/02-types/a-types-own-enum-helper-is-used.kav) | edges | conformance | A type's own `all` is used instead |
| [misuse-argument-given](misuse-argument-given.kav) | misuse | negative | An argument given |
| n/a | fails | | It can't fail while running |
| [recipes-count-orders-by-status](recipes-count-orders-by-status.kav) | recipes | positive | Orders counted in each status |
| [recipes-menu-of-sizes](recipes-menu-of-sizes.kav) | recipes | positive | A numbered menu with one line per size |
| [recipes-attendance-with-zeros](recipes-attendance-with-zeros.kav) | recipes | positive | Attendance per mark, zeros included |
| n/a | stages | | It takes no value and always gives the same list, known or not |
