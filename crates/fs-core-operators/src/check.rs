//! Check: the operator kind that turns an input into a list of findings.
//!
//! Pattern: extends chain of marker traits (Operator -> Check); a finding is data, never a refusal.

use crate::{Missing, Operator, Outcome, Refusal};

/// A check: code (or any input) goes in, the list of findings comes out (an empty list is a clean input).
///
/// A finding is DATA, never a `No`: a `No` means the input cannot be checked (unreadable, wrong kind). The finding type `F` is
/// the kind of the finding object; this crate does not depend on it.
///
/// An implementer that did not read the input (a language or file kind it does not handle) answers `Nothing`, never `Yes` with an empty list.
///
/// A gate calls [`findings`], never `decide` directly: matching a `Nothing` of `decide` as clean would pass an input the check did not read.
pub trait Check<F>: Operator<Yes = Vec<F>> {}

/// Why a check gave no list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unchecked {
    /// The input cannot be checked.
    No(Refusal),
    /// The check needs something that is not there yet.
    NotYet(Missing),
    /// The check has no opinion on this input (a language or file kind it does not read). This is NOT a clean input: a gate must not pass it.
    NoOpinion,
}

/// Ask a check for its findings: a yes is the list (empty = clean), a nothing is `Unchecked::NoOpinion` (never an empty list), a no or a not-yet is `Unchecked` too.
///
/// # Errors
/// `Unchecked` when the input cannot be checked, something is missing, or the check has no opinion.
pub fn findings<C, F>(check: &C, input: &C::Input) -> Result<Vec<F>, Unchecked>
where
    C: Check<F> + ?Sized,
{
    match check.decide(input) {
        Outcome::Yes(list) => Ok(list),
        Outcome::Nothing => Err(Unchecked::NoOpinion),
        Outcome::No(refusal) => Err(Unchecked::No(refusal)),
        Outcome::NotYet(missing) => Err(Unchecked::NotYet(missing)),
    }
}
