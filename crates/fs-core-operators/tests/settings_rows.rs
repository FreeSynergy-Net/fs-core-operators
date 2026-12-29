//! Rows: the values an operator used are copied into its record.

use std::cell::RefCell;
use std::collections::BTreeMap;

use fs_core_operators::{Floor, FloorRead, OperatorSettings, Reading, SettingValue};

/// A settings input a test can change after a record was made.
struct Sheet(RefCell<BTreeMap<String, SettingValue>>);

impl Sheet {
    fn with(key: &str, value: i64) -> Self {
        let sheet = Self(RefCell::new(BTreeMap::new()));
        sheet.set(key, value);
        sheet
    }

    fn set(&self, key: &str, value: i64) {
        self.0
            .borrow_mut()
            .insert(key.to_owned(), SettingValue::Number(value));
    }
}

impl OperatorSettings for Sheet {
    fn value(&self, key: &str) -> Option<SettingValue> {
        self.0.borrow().get(key).cloned()
    }
}

#[test]
fn a_later_settings_change_never_changes_an_earlier_record() {
    let sheet = Sheet::with("quorum", 5);
    let mut reading = Reading::new(&sheet);
    assert_eq!(reading.get("quorum"), Some(SettingValue::Number(5)));
    let record = reading.into_record();
    sheet.set("quorum", 9);
    assert_eq!(record.get("quorum"), Some(&SettingValue::Number(5)));
}

#[test]
fn a_replay_reads_the_recorded_value_not_todays_setting() {
    let sheet = Sheet::with("quorum", 5);
    let mut reading = Reading::new(&sheet);
    let _ = reading.get("quorum");
    let record = reading.into_record();
    sheet.set("quorum", 9);
    let mut replay = Reading::new(&record);
    assert_eq!(replay.get("quorum"), Some(SettingValue::Number(5)));
}

#[test]
fn only_used_values_are_recorded() {
    let sheet = Sheet::with("quorum", 5);
    sheet.set("unused", 1);
    let mut reading = Reading::new(&sheet);
    assert_eq!(reading.get("missing"), None);
    let _ = reading.get("quorum");
    let record = reading.into_record();
    assert_eq!(record.len(), 1);
    assert!(record.get("unused").is_none());
}

#[test]
fn a_floored_read_takes_the_stricter_value_and_records_it() {
    let sheet = Sheet::with("quorum", 5);
    let mut reading = Reading::new(&sheet);
    assert_eq!(reading.get_floored("quorum", Floor::at_least(3)), Ok(5));
    assert_eq!(
        reading.into_record().get("quorum"),
        Some(&SettingValue::Number(5))
    );
}

#[test]
fn a_floored_read_refuses_a_looser_setting_and_records_nothing() {
    let sheet = Sheet::with("quorum", 2);
    let mut reading = Reading::new(&sheet);
    assert!(reading.get_floored("quorum", Floor::at_least(3)).is_err());
    assert!(reading.into_record().is_empty());
}

#[test]
fn an_unset_floored_key_uses_the_code_floor_and_records_it() {
    let sheet = Sheet::with("other", 1);
    let mut reading = Reading::new(&sheet);
    assert_eq!(reading.get_floored("quorum", Floor::at_least(3)), Ok(3));
    assert_eq!(
        reading.into_record().get("quorum"),
        Some(&SettingValue::Number(3))
    );
}

#[test]
fn a_floored_read_of_a_wrong_kind_refuses_and_records_nothing() {
    let sheet = Sheet::with("quorum", 5);
    sheet
        .0
        .borrow_mut()
        .insert("quorum".to_owned(), SettingValue::Text("five".to_owned()));
    let mut reading = Reading::new(&sheet);
    assert_eq!(
        reading.get_floored("quorum", Floor::at_least(3)),
        Err(FloorRead::WrongKind)
    );
    assert_eq!(reading.into_record().get("quorum"), None);
}
