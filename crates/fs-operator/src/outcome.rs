//! The answer of an operator.
//!
//! Pattern: closed answer object (never a bool). The four kinds are the ones of the decision standard
//! (Q19) and of the workflow runner: yes, no with a reason, nothing, not yet.

/// Why an operator said no: the operator and a stable code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The `name` of the operator that refused.
    pub by: String,
    /// The stable code of the reason.
    pub code: String,
}

/// What is missing for a not-yet: the operator and a stable code that says what to wait for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missing {
    /// The `name` of the operator that waits.
    pub by: String,
    /// The stable code of what is missing.
    pub code: String,
}

/// The answer of an operator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome<Y> {
    /// Yes, with what the operator carries.
    Yes(Y),
    /// No, with the reason.
    No(Refusal),
    /// The decision has no say here.
    Nothing,
    /// Not yet: something is missing, ask again later.
    NotYet(Missing),
}

impl<Y> Outcome<Y> {
    /// A no from `by` with `code`.
    #[must_use]
    pub fn no(by: &str, code: &str) -> Self {
        Self::No(Refusal {
            by: by.to_owned(),
            code: code.to_owned(),
        })
    }

    /// A not-yet from `by` with `code`.
    #[must_use]
    pub fn not_yet(by: &str, code: &str) -> Self {
        Self::NotYet(Missing {
            by: by.to_owned(),
            code: code.to_owned(),
        })
    }

    /// True for a yes.
    #[must_use]
    pub fn is_yes(&self) -> bool {
        matches!(self, Self::Yes(_))
    }

    /// The same kind of answer with the yes value dropped.
    #[must_use]
    pub fn forget(self) -> Outcome<()> {
        match self {
            Self::Yes(_) => Outcome::Yes(()),
            Self::No(refusal) => Outcome::No(refusal),
            Self::Nothing => Outcome::Nothing,
            Self::NotYet(missing) => Outcome::NotYet(missing),
        }
    }
}
