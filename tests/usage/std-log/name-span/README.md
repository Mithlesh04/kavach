# std.log.name_span

`log.name_span(name: String)`: renames the current span, once the code knows what it is doing; outside a span it does nothing. A name should be one of a few, such as a route's pattern, not text with ids in it. Spec [14.12](../../../../docs/spec/14-standard-library/12-log.md#traces).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-name-a-route](basic-name-a-route.kav) | basic | positive | the trace goes on |
| n/a | forms | | one way to write it: `log.name_span(name)` |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-name-from-a-route](inputs-a-name-from-a-route.kav) | inputs | positive | a name from a template |
| n/a | types | | the name is always a `String` |
| [nest-in-a-helper-called-in-a-span](nest-in-a-helper-called-in-a-span.kav) | nest | positive | in a helper |
| n/a | chain | | it gives nothing |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | in a `match` arm |
| [mix-each-span-of-a-loop](mix-each-span-of-a-loop.kav) | mix | positive | a span in each round of a `for` loop |
| [mix-named-arguments-and-an-if](mix-named-arguments-and-an-if.kav) | mix | positive | a name from an `if`, in a helper with a default argument |
| [edges-outside-a-span](edges-outside-a-span.kav) | edges | positive | outside a span, an empty name |
| [misuse-a-name-span-as-a-value](misuse-a-name-span-as-a-value.kav) | misuse | negative | its result kept |
| n/a | fails | | it never fails: outside a span it does nothing |
| [recipes-name-by-the-matched-route](recipes-name-by-the-matched-route.kav) | recipes | positive | a router names the span by its pattern |
| [recipes-name-each-job-by-its-kind](recipes-name-each-job-by-its-kind.kav) | recipes | positive | each job's span named by its kind in a `match` arm |
| [recipes-a-helper-called-in-and-out-of-a-span](recipes-a-helper-called-in-and-out-of-a-span.kav) | recipes | positive | one helper, inside a span and outside any |
| n/a | stages | | no contract on the name: every stage does the same |
