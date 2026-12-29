//! Filter and Guard: the two children of the chain Operator -> Filter -> Guard.
//!
//! Pattern: extends chain of marker traits; a child only adds, never takes away.

use crate::{Operator, Outcome};

/// A filter: an operator kind that says so by `impl Filter`. What comes out is what came in, or nothing, with a reason. A yes carries no value because
/// the caller keeps its input unchanged (the output type is the input type).
pub trait Filter: Operator<Yes = ()> {}

/// A guard: a filter under the fixed security reading. Only a yes lets something through; every other
/// answer is a refusal (fail closed). Binding and making a guard are human-only and live in the guard
/// repo; this trait only names the type. Security code takes the sealed guard type of `fs-core-operators-guard`,
/// never `impl Guard` or `dyn Guard` from outside.
pub trait Guard: Filter {}

/// Whether a guard lets the input through: only `Yes`; `No`, `Nothing` and `NotYet` all refuse.
#[must_use]
pub fn admits<G: Guard + ?Sized>(guard: &G, input: &G::Input) -> bool {
    matches!(guard.decide(input), Outcome::Yes(()))
}
