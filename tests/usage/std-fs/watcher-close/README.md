# std.fs.Watcher.close

`w.close()` stops a watcher from `fs.watch`; after it, `w.next()` gives `none` at once instead of waiting. A watcher stops anyway when its last holder ends ([spec 14.3, Watching for changes](../../../../docs/spec/14-standard-library/03-fs.md#watching-for-changes)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-more-changes](basic-no-more-changes.kav) | basic | positive | after `close`, `next` gives `none` and a default is used |
| n/a | forms | | it takes no argument: there is one way to write it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no argument |
| n/a | types | | it takes nothing and gives nothing; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper](places-in-a-helper.kav) | places | positive | in a helper given the watcher |
| [mix-close-every-watcher-in-a-list](mix-close-every-watcher-in-a-list.kav) | mix | positive | watchers in a list, closed in a `for` loop with an `if` |
| [edges-folder-removed-after-close](edges-folder-removed-after-close.kav) | edges | positive | the watched folder removed after `close` |
| [watch: edges-closed-watcher](../watch/edges-closed-watcher.kav) | edges | positive | `next()` after `close()` is printed as `none` |
| [misuse-its-value-used](misuse-its-value-used.kav) | misuse | negative | its value printed, where it gives none |
| [misuse-try-on-close](misuse-try-on-close.kav) | misuse | warning | `try` on a call that can't fail |
| n/a | fails | | `close` never fails |
| [recipes-stop-watching-on-quit](recipes-stop-watching-on-quit.kav) | recipes | positive | an editor closes its watcher on quit, and a `next()` loop ends |
| [watch: recipes-stop-when-closed](../watch/recipes-stop-when-closed.kav) | recipes | positive | a `next()` loop on a closed watcher ends at once |
| [stages-close-on-the-fake-disk](stages-close-on-the-fake-disk.kav) | stages | positive | under `kavach test` with `Fs = fake` |
