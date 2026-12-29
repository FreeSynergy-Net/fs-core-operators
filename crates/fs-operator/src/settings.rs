//! Settings as an input, and the record of the values an operator used.
//!
//! Pattern: input object + recording reader. The operator never reads a file or the settings module;
//! the host resolves the settings stack and hands over an `OperatorSettings`. Every value read is
//! COPIED into a `Record`; a replay reads the record, never today's setting.

use std::collections::BTreeMap;

use crate::floor::{Floor, FloorBroken};

/// A setting value. A minimal stand-in until the core value type is released (card in CHECKLIST.md).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingValue {
    /// A whole number.
    Number(i64),
    /// A switch.
    Flag(bool),
    /// A text.
    Text(String),
}

/// The settings face an operator reads (the second parent of a settings object).
pub trait OperatorSettings {
    /// The resolved value of a key, `None` when the key is not set.
    fn value(&self, key: &str) -> Option<SettingValue>;
}

/// The copies of the values an operator used, kept with its decision or run record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    values: BTreeMap<String, SettingValue>,
}

impl Record {
    /// The copied value of a key.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&SettingValue> {
        self.values.get(key)
    }

    /// How many values were used.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// True when no value was used.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

/// A record is itself a settings input, so a replay reads the recorded values.
impl OperatorSettings for Record {
    fn value(&self, key: &str) -> Option<SettingValue> {
        self.values.get(key).cloned()
    }
}

/// Reads settings and copies each value read into a record.
pub struct Reading<'a, S: OperatorSettings + ?Sized> {
    source: &'a S,
    record: Record,
}

impl<'a, S: OperatorSettings + ?Sized> Reading<'a, S> {
    /// Start reading from `source`.
    #[must_use]
    pub fn new(source: &'a S) -> Self {
        Self {
            source,
            record: Record::default(),
        }
    }

    /// Read a value and copy it into the record.
    pub fn get(&mut self, key: &str) -> Option<SettingValue> {
        let found = self.source.value(key)?;
        self.record.values.insert(key.to_owned(), found.clone());
        Some(found)
    }

    /// Read a number against a code floor: the code floor when the key is not set (or not a number),
    /// else the setting when it is equal or stricter. The value used is copied into the record.
    ///
    /// # Errors
    /// `FloorBroken` when the setting is looser than the floor; nothing is recorded then.
    pub fn get_floored(&mut self, key: &str, floor: Floor<i64>) -> Result<i64, FloorBroken<i64>> {
        let Some(SettingValue::Number(wanted)) = self.source.value(key) else {
            let used = floor.get();
            self.record
                .values
                .insert(key.to_owned(), SettingValue::Number(used));
            return Ok(used);
        };
        let used = floor.tighten(wanted)?.get();
        self.record
            .values
            .insert(key.to_owned(), SettingValue::Number(used));
        Ok(used)
    }

    /// Finish and hand over the record.
    #[must_use]
    pub fn into_record(self) -> Record {
        self.record
    }
}
