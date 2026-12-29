# Checklist: fs-operator

What is left to complete THIS repo. Tick the line in the same commit that does the work.

- [ ] CI proof: run the rows (no local test run was made; only `cargo check -p fs-operator --tests`), clippy pedantic and `semver.yml` (not copied: no registry baseline yet).
- [ ] Stand-ins: `SettingValue` (number, flag, text) and the plain `String` names/codes are local stand-ins; replace by the core value and code types of `fs-core-kinds` when released (0.2.0 wave, breaking).
- [ ] Kinds as data: operator kinds as signed catalog packages (Q51.4), the kit conformance rows for "total" and the shape (1->1, n->1, 1->n) declared as data on a kind (joint A1+A2 28.12.). Not in this head.
- [ ] Settings kind: the `operator-settings` parent kind object, the two-parent rule with `Settings`, and the FLOOR mark in the schema live with fs-core-kinds / fs-module-setting (C2); here only the `Floor` value and `Reading` exist. Only whole-number floors are read (`get_floored`).
- [ ] `All` with no member or only `Nothing` members answers `Nothing`; the papers do not say. Guard mode (G2: an empty allow-list refuses) is the guard's reading via `admits`; confirm with the advisors.
- [ ] No `Or`, `Not`, k-of-n composites: Filter outside security mode keeps NOT/deny-lists (paper rule 2), a guard has none (user 24.12.). Add when a first user needs them.
- [ ] Compared kind / condition as a settings object (Q58): the filter kind narrows its input parent; the check lives with the object host (C2), not in this trait.
- [ ] Guard (fs-operator-guard, C4): the sealed tree type, registry, binding, human-only making, fail-closed errors/panics/timeouts, revision-bound pass (G4), AND with the compiled floor (G6). `Guard` here is only the marker; it is not sealed because the guard repo implements it.
- [ ] Signature operators `verify` and `sign` (fs-operator-signature, C16/C3), schedule (C8), tally (C8), theme (C15): consumers move onto this trait.
- [ ] Stream mode, Router / Distributor / Aggregator shapes, purity "same registry revision" (K2), transformer order (K1): papers say later or card; not invented here.
- [ ] `Refusal`: a BOUNDED typed detail (named facts, capped count and length, no free text) if two consumers need it (C8 nesting adapters are the first).
- [ ] check.yml pin moves at the pin round (K4).
- [ ] Cargo.lock (A2 K3): the program-code check refuses a Cargo.lock in a repo named `fs-<name>` ("a program is never compiled"); a core-family check wants one. The repo name decides: rename to a core-family name or drop K3 (A2/S to rule).
