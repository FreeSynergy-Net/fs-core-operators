# Changelog

Version = tag. No tag is set by the work branch.

## 0.1.0

Working version, only lightly tested, may change.

- First head, AI-written (Claude Sonnet 5.5): `Operator`, `Outcome`, `Filter`, `Guard`, `admits`, `All`, `Floor`, `OperatorSettings`, `Reading`, `Record`, and the `kit` (`FakeOperator`, `row_pure`, `row_names_itself`). Rows for `All` ordering, Filter and Guard as operators, the floor, and the settings record.
- The kit table rows: `Case`, `Promise`, `row_cases` (one panic listing every failed case; checks purity and that a refusal names its operator) and `row_fail_closed`.
- The operator kind `Check<F>` (code in, the list of findings out; a finding is data, never a refusal), `findings` and `Unchecked` (a no opinion is `Unchecked::NoOpinion`, never an empty list).
- The operator kind `Generate` (an input in, `Generated` out: the bytes, the digest of the content they were made from and the media type), `generated` and `Ungenerated` (nothing to make is `Ungenerated::Nothing`, never an empty file). A generator is pure; what it writes may run later, so no text of the input is written as code unescaped.
- `Generate`: `generated` treats a yes with no bytes as `Ungenerated::Nothing` (an empty file is never a result); the doc says a caller asks with `generated`, never `decide`, and that the digest is the digest of the input, so a check compares a written result with a NEW generation.
- Written with the help of Claude (Anthropic).
