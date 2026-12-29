//! The `All` composite: every member must say yes.
//!
//! Pattern: composite over filters (AND), order kept; the composite is itself a filter and can nest.

use crate::{Operator, Outcome};

/// All members must say yes. A `Nothing` member has no say and is skipped; the first `No` or `NotYet`
/// is returned unchanged (its `by` and code stay). Members are asked in order and the asking stops at
/// the first refusal or wait.
pub struct All<I: ?Sized> {
    name: String,
    members: Vec<Box<dyn Operator<Input = I, Yes = ()>>>,
}

impl<I: ?Sized> All<I> {
    /// An `All` with this kind name over `members` (kept in order).
    #[must_use]
    pub fn new(name: &str, members: Vec<Box<dyn Operator<Input = I, Yes = ()>>>) -> Self {
        Self {
            name: name.to_owned(),
            members,
        }
    }

    /// How many members there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.members.len()
    }

    /// True when there is no member.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }
}

impl<I: ?Sized> Operator for All<I> {
    type Input = I;
    type Yes = ();

    fn name(&self) -> &str {
        &self.name
    }

    fn version(&self) -> u32 {
        1
    }

    /// Yes when at least one member said yes and none said no or not-yet; `Nothing` when no member
    /// had a say (also with no member).
    fn decide(&self, input: &I) -> Outcome<()> {
        let mut said_yes = false;
        for member in &self.members {
            match member.decide(input) {
                Outcome::Yes(()) => said_yes = true,
                Outcome::Nothing => {}
                stop @ (Outcome::No(_) | Outcome::NotYet(_)) => return stop,
            }
        }
        if said_yes {
            Outcome::Yes(())
        } else {
            Outcome::Nothing
        }
    }
}

impl<I: ?Sized> crate::Filter for All<I> {}
