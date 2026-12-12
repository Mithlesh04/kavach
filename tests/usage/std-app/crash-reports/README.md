# std.app.crash_reports

`app.crash_reports(folder) ! AppError` makes the folder, and from then on a panic that ends the program also writes a report into it: a file `crash-<time>.txt` with the message, where it happened, the functions that were running, the program, Kavach's version, the system and the time. It needs `Fs.write`. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

`std.app` is experimental (spec 12.8): its items get `basic` cases only until it is stable. The case makes a folder in its own folder, so it runs only in a throwaway container (`Needs: files`).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-makes-the-folder](basic-makes-the-folder.kav) | basic | positive | the folder is made, and no report without a panic |
| [conformance: app-a-crash-report-names-the-program](../../../conformance/14-standard-library/app-a-crash-report-names-the-program.kav) | basic | conformance | a report after a panic: already a conformance test, linked, not copied |
| [conformance: app-crash-reports-need-fs-write](../../../conformance/14-standard-library/app-crash-reports-need-fs-write.kav) | misuse | negative | already a conformance test, linked, not copied |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
