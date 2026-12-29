# fs-core-operators

The home of the operator base trait (one family repo for all operator kinds). A library crate with no dependencies. First version 0.1.0 (working version, only lightly tested, may change).

## What it is

1. `Operator`: objects in, one `Outcome` out. Pure (same input, same answer, no write). It has a stable `name` (also the `by` of every refusal) and a `version`.
2. `Outcome<Y>`: `Yes(Y)`, `No(Refusal { by, code })`, `Nothing` (no say), `NotYet(Missing { by, code })`. These are the four kinds of the decision standard (Q19) and of the workflow runner; there is no bool.
3. `Filter` extends `Operator` (what comes out is what came in, or nothing, with a reason: a yes carries `()`), `Guard` extends `Filter` (the security reading: `admits` lets only a yes through; no, nothing and not-yet all refuse). The differences are types, not methods.
4. `All`: every member must say yes; a `Nothing` member has no say and is skipped; the first no or not-yet is returned unchanged, in the order of the list.
5. `Floor<T>`: a code floor (`at_least` or `at_most`) that a setting may only tighten (`tighten`), never loosen (`FloorBroken`).
6. `OperatorSettings`: the settings input an operator reads (the second parent of a settings object). The operator reads no config of its own. `Reading` copies every value it reads into a `Record`; a replay reads the `Record` (it is itself an `OperatorSettings`), never today's setting.
7. `kit`: `FakeOperator`, `row_pure`, `row_names_itself`.

Rows are in `crates/fs-core-operators/tests/`.

Written with the help of Claude (Anthropic).
