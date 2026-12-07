# module

One file is one module: `src/orders.kav` is `orders`, and `src/billing/invoice.kav` is `billing.invoice`. Everything in a module is private unless marked `pub`; a file other than the entry file holds declarations and module constants only. Spec [10.1](../../../../docs/spec/10-modules-and-packages/01-modules.md), [10.3](../../../../docs/spec/10-modules-and-packages/03-project-layout.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-file-one-module](basic-one-file-one-module.kav) | basic | positive | `src/prices.kav` is the module `prices` |
| [forms-nested-folders](forms-nested-folders.kav) | forms | positive | `src/shop/billing/tax.kav` is `shop.billing.tax` |
| [forms-constants-only](forms-constants-only.kav) | forms | positive | a module holding only pub constants |
| [forms-same-file-name-in-two-folders](forms-same-file-name-in-two-folders.kav) | forms | positive | two `report.kav` files in two folders, renamed apart |
| [places-type-from-another-module](places-type-from-another-module.kav) | places | positive | a record made in one module, read in another |
| [mix-private-helper](mix-private-helper.kav) | mix | positive | a pub function calls its module's private helper inside `map` |
| [misuse-folder-left-out](misuse-folder-left-out.kav) | misuse | negative | a folder module named without its folder |
| [recipes-catalog-and-invoice](recipes-catalog-and-invoice.kav) | recipes | positive | prices in one module, invoices in a folder module |
| [stages-error-in-a-function-never-called](stages-error-in-a-function-never-called.kav) | stages | negative | a type error in a function never called stops `check` |

Not written: a statement or a `main` in a file other than the entry file. Its error is in that other file, and the format has no marker or `Fix:` for a line of a `File:`. Conformance tests already cover: [only-the-entry-has-main](../../../conformance/10-modules/only-the-entry-has-main/src/main.kav), [an-extend-in-the-package-sees-private-fields](../../../conformance/10-modules/an-extend-in-the-package-sees-private-fields/src/main.kav), [pub-consts-are-read-from-other-modules](../../../conformance/10-modules/pub-consts-are-read-from-other-modules/src/main.kav).
