//! A value with a code floor that a setting may only tighten.
//!
//! Pattern: monotone value object (CLAUDE-2 rule 10: stricter yes, weaker never).

/// Which way is stricter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Larger is stricter (a minimum quorum).
    Higher,
    /// Smaller is stricter (a ceiling).
    Lower,
}

/// A wanted value was looser than the floor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FloorBroken<T> {
    /// The floor of the code.
    pub floor: T,
    /// The looser value that was wanted.
    pub wanted: T,
}

/// A code floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Floor<T> {
    value: T,
    direction: Direction,
}

impl<T: PartialOrd + Copy> Floor<T> {
    /// A floor where larger is stricter: the value is a minimum.
    #[must_use]
    pub fn at_least(value: T) -> Self {
        Self {
            value,
            direction: Direction::Higher,
        }
    }

    /// A floor where smaller is stricter: the value is a ceiling.
    #[must_use]
    pub fn at_most(value: T) -> Self {
        Self {
            value,
            direction: Direction::Lower,
        }
    }

    /// The value in force.
    #[must_use]
    pub fn get(&self) -> T {
        self.value
    }

    /// Take the wanted value when it is equal or stricter.
    ///
    /// # Errors
    /// `FloorBroken` when `wanted` is looser than the value in force (or not comparable).
    pub fn tighten(self, wanted: T) -> Result<Self, FloorBroken<T>> {
        let stricter = match self.direction {
            Direction::Higher => wanted >= self.value,
            Direction::Lower => wanted <= self.value,
        };
        if stricter {
            Ok(Self {
                value: wanted,
                ..self
            })
        } else {
            Err(FloorBroken {
                floor: self.value,
                wanted,
            })
        }
    }
}
