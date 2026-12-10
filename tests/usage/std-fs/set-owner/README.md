# std.fs.set_owner

`fs.set_owner(path, owner: none, group: none) ! FsError` gives a file or folder another owner or group, by their Unix ids; one left out is kept. Only an administrator gives a file to another user, so no case here does: they keep the ids a file already has. On Windows `owner` and `group` are `none`. It needs `Fs.write` ([spec 14.3, File details and permissions](../../../../docs/spec/14-standard-library/03-fs.md#file-details-and-permissions)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keep-the-group-of-another-file](basic-keep-the-group-of-another-file.kav) | basic | positive | a copy gets the group of its source; the owner is kept |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `set_owner` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | ids from `info` are covered by basic and conformance; ids written out would name a real user, which needs an administrator |
| [conformance: fs-set-owner-keeps-what-is-left-out](../../../conformance/14-standard-library/fs-set-owner-keeps-what-is-left-out.kav) | inputs | positive | ids from `info` given back |
| n/a | types | | it takes paths and plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that passes its error on with `try`: row `set_owner` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | for each of two files, in a `for` loop: row `set_owner` |
| [edges-windows-without-ids-does-nothing](edges-windows-without-ids-does-nothing.kav) | edges | positive | Windows: no ids, nothing done |
| [misuse-name-for-id](misuse-name-for-id.kav) | misuse | negative | a user name where an id goes |
| [conformance: fs-set-owner-needs-fs-write](../../../conformance/14-standard-library/fs-set-owner-needs-fs-write.kav) | misuse | negative | it needs `Fs.write` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | an owner or a group past 4294967295 |
| [fails-windows-has-no-owners](fails-windows-has-no-owners.kav) | fails | failure | Windows: an id fails |
| [conformance: fs-set-owner-refuses-ids-below-zero](../../../conformance/14-standard-library/fs-set-owner-refuses-ids-below-zero.kav) | fails | failure | ids below 0 |
| [recipes-copy-keeping-the-owner](recipes-copy-keeping-the-owner.kav) | recipes | positive | a copy given its original's owner and group |
| [recipes-give-files-the-folder-owner](recipes-give-files-the-folder-owner.kav) | recipes | positive | each file given the folder's owner and group |
| [recipes-refuse-an-id-out-of-range](recipes-refuse-an-id-out-of-range.kav) | recipes | positive | owner ids from the arguments outside 0 to 4294967295 refused (Linux, macOS) |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.set_owner` | stages | negative | a function that lists only `Fs.read` is refused at check |
| n/a | stages (folder) | | on Windows `set_owner` with an id fails with `Failed`; the spec doesn't say whether `Denied` comes first |
| [stages-fake-disk-fails](stages-fake-disk-fails.kav) | stages (fake disk) | positive | the disk in memory has no owners: `set_owner` with an id fails with `Failed` |
