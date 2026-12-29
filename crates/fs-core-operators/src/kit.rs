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

/// What a case promises: the answer without the name of the operator (the row checks that `by` is the operator's own name).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Promise<Y> {
    /// A yes carrying this value.
    Yes(Y),
    /// A no with this code.
    No {
        /// The refusal code.
        code: String,
    },
    /// A not-yet with this code.
    NotYet {
        /// The missing-thing code.
        code: String,
    },
    /// Nothing: the operator has no opinion.
    Nothing,
}

/// One row of a table: an input and the answer it must get.
#[derive(Clone, Debug)]
pub struct Case<I, Y> {
    /// The input given to the operator.
    pub given: I,
    /// The answer promised for it.
    pub promised: Promise<Y>,
}

/// Row: every case gets its promised answer (a yes with an equal value; a no or a not-yet named by the operator itself with the promised code; nothing only when
/// promised), and every case is pure and names itself. All failed rows are listed in ONE panic.
///
/// # Panics
/// When a case does not get its promised answer, naming the operator, the case index, the promise and the answer.
pub fn row_cases<O>(operator: &O, cases: &[Case<O::Input, O::Yes>])
where
    O: Operator + ?Sized,
    O::Input: Sized,
    O::Yes: PartialEq + std::fmt::Debug,
{
    assert!(
        !cases.is_empty(),
        "{}: row_cases needs at least one case",
        operator.name()
    );
    let mut failed: Vec<String> = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let got = operator.decide(&case.given);
        let name = operator.name();
        let ok = match (&case.promised, &got) {
            (Promise::Yes(want), Outcome::Yes(have)) => want == have,
            (Promise::No { code }, Outcome::No(refusal)) => {
                refusal.by == name && &refusal.code == code
            }
            (Promise::NotYet { code }, Outcome::NotYet(missing)) => {
                missing.by == name && &missing.code == code
            }
            (Promise::Nothing, Outcome::Nothing) => true,
            _ => false,
        };
        if !ok {
            failed.push(format!(
                "{name} case {index}: promised {:?} got {got:?}",
                case.promised
            ));
        }
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            row_pure(operator, &case.given);
            row_names_itself(operator, &case.given);
        }))
        .is_err()
        {
            failed.push(format!(
                "{name} case {index}: not pure or does not name itself"
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Row: an input the operator cannot read gets a no or a not-yet, never a yes and never nothing (fail closed).
///
/// # Panics
/// When the answer is a yes or nothing.
pub fn row_fail_closed<O: Operator + ?Sized>(operator: &O, unreadable: &O::Input) {
    let (by, name) = match operator.decide(unreadable) {
        Outcome::No(refusal) => (refusal.by, operator.name()),
        Outcome::NotYet(missing) => (missing.by, operator.name()),
        Outcome::Yes(_) | Outcome::Nothing => panic!(
            "{} must fail closed on an unreadable input (a no or a not-yet)",
            operator.name()
        ),
    };
    assert_eq!(
        by, name,
        "a fail-closed refusal must name the operator that gave it"
    );
}
