//! The operator base trait of FreeSynergy.
//!
//! Pattern: the root of one family of kinds. `Operator` takes objects in and gives an [`Outcome`] out;
//! `Filter` extends it (what comes out is what came in, or nothing, with a reason); `Guard` extends
//! `Filter` (the fixed security reading: only a yes passes). Differences are TYPES, not methods.
//! Settings arrive as an input (`OperatorSettings`), never read by the operator; a setting may only
//! tighten a code `Floor`.
//!
//! # Guarantees
//! 1. An operator is pure: the same input gives the same outcome, nothing is written.
//! 2. A refusal (`No`) and a wait (`NotYet`) name the operator (`by`) and carry a stable code.
//! 3. `All` answers yes only when every member says yes; the first no or not-yet is returned as it is.
//! 4. A `Floor` is never loosened by a setting.
//! 5. A `Record` holds copies of the setting values an operator used; a replay reads the copies.

pub mod all;
pub mod check;
pub mod filter;
pub mod floor;
pub mod generate;
pub mod kit;
pub mod outcome;
pub mod settings;

pub use all::All;
pub use check::{Check, Unchecked, findings};
pub use filter::{Filter, Guard, admits};
pub use floor::{Direction, Floor, FloorBroken};
pub use generate::{Generate, Generated, Ungenerated, generated};
pub use outcome::{Missing, Outcome, Refusal};
pub use settings::{FloorRead, OperatorSettings, Reading, Record, SettingValue};

/// An operator: objects in, one [`Outcome`] out. Pure and without side effects.
pub trait Operator {
    /// What the operator judges (the domain is this type, not a method).
    type Input: ?Sized;
    /// What a yes carries (for a filter nothing: the input passes unchanged).
    type Yes;

    /// The stable kind name, also the `by` of every refusal this operator gives.
    fn name(&self) -> &str;

    /// The version of the kind; a change of behaviour raises it.
    fn version(&self) -> u32;

    /// Decide about the input.
    fn decide(&self, input: &Self::Input) -> Outcome<Self::Yes>;
}
