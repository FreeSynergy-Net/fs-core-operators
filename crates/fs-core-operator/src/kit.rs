//! The test kit: a fake operator and the conformance row functions.
//!
//! Pattern: kit of rows; each row function panics with a clear message when an operator breaks it.

use std::marker::PhantomData;

use crate::{Operator, Outcome};

/// An operator that gives a fixed answer and keeps the name it is given.
pub struct FakeOperator<I: ?Sized> {
    name: String,
    answer: Outcome<()>,
    input: PhantomData<fn(&I)>,
}

impl<I: ?Sized> FakeOperator<I> {
    /// A fake that always says `answer`.
    #[must_use]
    pub fn new(name: &str, answer: Outcome<()>) -> Self {
        Self {
            name: name.to_owned(),
            answer,
            input: PhantomData,
        }
    }

    /// A fake that says yes.
    #[must_use]
    pub fn yes(name: &str) -> Self {
        Self::new(name, Outcome::Yes(()))
    }

    /// A fake that says no with `code`, naming itself in `by`.
    #[must_use]
    pub fn no(name: &str, code: &str) -> Self {
        Self::new(name, Outcome::no(name, code))
    }

    /// A fake that says not-yet with `code`, naming itself in `by`.
    #[must_use]
    pub fn not_yet(name: &str, code: &str) -> Self {
        Self::new(name, Outcome::not_yet(name, code))
    }
}

impl<I: ?Sized> Operator for FakeOperator<I> {
    type Input = I;
    type Yes = ();

    fn name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> u32 {
        1
    }

    fn decide(&self, _input: &I) -> Outcome<()> {
        self.answer.clone()
    }
}

/// Row: the same input gives the same outcome (purity).
///
/// # Panics
/// When two asks differ.
pub fn row_pure<O>(operator: &O, input: &O::Input)
where
    O: Operator + ?Sized,
    O::Yes: PartialEq + std::fmt::Debug,
{
    assert_eq!(
        operator.decide(input),
        operator.decide(input),
        "{} is not pure",
        operator.name()
    );
}

/// Row: a no or a not-yet names the operator in `by`, and the code is not empty.
///
/// # Panics
/// When `by` is not the operator's name or the code is empty.
pub fn row_names_itself<O: Operator + ?Sized>(operator: &O, input: &O::Input) {
    let (by, code) = match operator.decide(input) {
        Outcome::No(refusal) => (refusal.by, refusal.code),
        Outcome::NotYet(missing) => (missing.by, missing.code),
        Outcome::Yes(_) | Outcome::Nothing => return,
    };
    assert_eq!(
        by,
        operator.name(),
        "a refusal must name the operator that gave it"
    );
    assert!(!code.is_empty(), "a refusal must carry a code");
}

impl<I: ?Sized> crate::Filter for FakeOperator<I> {}
