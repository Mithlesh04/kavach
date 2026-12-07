# break

`break` leaves the innermost loop; `break name` leaves the loop with that label.

Spec: [4.6 break and continue](../../../../docs/spec/04-control-flow.md#46-break-and-continue). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/04-control-flow](../../../conformance/04-control-flow/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-stop-at-first](basic-stop-at-first.kav) | basic | positive | break leaves the loop at once, so the items after it are not visited. |
| [forms-labeled](forms-labeled.kav) | forms | positive | `break name` leaves the labeled outer loop from inside an inner one. |
| [places-match-arm](places-match-arm.kav) | places | positive | A match arm inside a loop may be a break, which leaves the loop. |
| [mix-retry-until-ready](mix-retry-until-ready.kav) | mix | positive | An endless while loop counts its rounds in a let and breaks when a check passes. |
| [misuse-in-a-lambda](misuse-in-a-lambda.kav) | misuse | negative | A lambda's body is a function of its own, so a break inside it can't leave a loop outside. |
| [recipes-first-free-hour](recipes-first-free-hour.kav) | recipes | positive | A loop over the working hours stops at the first hour that isn't booked. |
| [stages-break-never-reached](stages-break-never-reached.kav) | stages | failure | A for over known numbers whose body can break is not checked while compiling, so when the break is never reached the index past the end panics while running. |
