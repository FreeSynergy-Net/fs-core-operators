//! Rows: a floor is only tightened, never loosened.

use fs_core_operators::{Floor, FloorBroken};

#[test]
fn a_minimum_refuses_a_lower_value() {
    let floor = Floor::at_least(3_i64);
    assert_eq!(
        floor.tighten(2),
        Err(FloorBroken {
            floor: 3,
            wanted: 2
        })
    );
}

#[test]
fn a_minimum_accepts_equal_and_higher() {
    let floor = Floor::at_least(3_i64);
    assert_eq!(floor.tighten(3).unwrap().get(), 3);
    assert_eq!(floor.tighten(5).unwrap().get(), 5);
}

#[test]
fn a_ceiling_refuses_a_higher_value_and_accepts_equal_and_lower() {
    let floor = Floor::at_most(10_i64);
    assert_eq!(
        floor.tighten(11),
        Err(FloorBroken {
            floor: 10,
            wanted: 11
        })
    );
    assert_eq!(floor.tighten(10).unwrap().get(), 10);
    assert_eq!(floor.tighten(4).unwrap().get(), 4);
}

#[test]
fn a_tightened_floor_cannot_be_loosened_again() {
    let tightened = Floor::at_least(3_i64).tighten(5).unwrap();
    assert!(tightened.tighten(4).is_err());
}
