# Checklist: fs-core-operators

What is left to complete THIS repo. Tick the line in the same commit that does the work.

- [ ] CI proof: run the rows (no local test run was made; only `cargo check -p fs-core-operators --tests`), clippy pedantic and `semver.yml` (not copied: no registry baseline yet).
- [ ] Stand-ins: `SettingValue` (number, flag, text) and the plain `String` names/codes are local stand-ins; replace by the core value and code types of `fs-core-kinds` when released (0.2.0 wave, breaking).
- [ ] Kinds as data: operator kinds as signed catalog packages (Q51.4), the kit conformance rows for "total" and the shape (1->1, n->1, 1->n) declared as data on a kind. Not in this head.
- [ ] Settings kind: the `operator-settings` parent kind object, the two-parent rule with `Settings`, and the FLOOR mark in the schema live with fs-core-kinds / fs-module-setting (the object host owner); here only the `Floor` value and `Reading` exist. Only whole-number floors are read (`get_floored`).
- [ ] `All` with no member or only `Nothing` members answers `Nothing`; the papers do not say. Guard mode (G2: an empty allow-list refuses) is the guard's reading via `admits`; confirm with the advisors.
- [ ] No `Or`, `Not`, k-of-n composites: Filter outside security mode keeps NOT/deny-lists (paper rule 2), a guard has none (user 24.12.). Add when a first user needs them.
- [ ] Compared kind / condition as a settings object (Q58): the filter kind narrows its input parent; the check lives with the object host, not in this trait.
- [ ] Guard (fs-core-operators-guard): the sealed tree type, registry, binding, human-only making, fail-closed errors/panics/timeouts, revision-bound pass (G4), AND with the compiled floor (G6). `Guard` here is only the marker; it is not sealed because the guard repo implements it.
- [ ] Signature operators `verify` and `sign` (fs-core-operators-signature), schedule (module event), tally (module decisions), theme (module themes): consumers move onto this trait.
- [ ] Stream mode, Router / Distributor / Aggregator shapes, purity "same registry revision" (K2), transformer order (K1): papers say later or card; not invented here.
- [ ] `Refusal`: a BOUNDED typed detail (named facts, capped count and length, no free text) if two consumers need it (the nesting rules of fs-module-groups are the first).
- [ ] check.yml pin moves at the pin round (K4).
