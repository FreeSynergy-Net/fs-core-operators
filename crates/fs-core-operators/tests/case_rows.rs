//! Rows of the table kit: `row_cases` and `row_fail_closed`.

use fs_core_operators::kit::{Case, FakeOperator, Promise, row_cases, row_fail_closed};
use fs_core_operators::{Operator, Outcome};

struct Even;

impl Operator for Even {
    type Input = u32;
    type Yes = u32;
    fn name(&self) -> &'static str {
        "even"
    }
    fn version(&self) -> u32 {
        1
    }
    fn decide(&self, input: &u32) -> Outcome<u32> {
        if *input == 0 {
            Outcome::Nothing
        } else if input.is_multiple_of(2) {
            Outcome::Yes(*input)
        } else {
            Outcome::no("even", "number.odd")
        }
    }
}

fn case(given: u32, promised: Promise<u32>) -> Case<u32, u32> {
    Case { given, promised }
}

#[test]
fn a_table_that_matches_passes() {
    row_cases(
        &Even,
        &[
            case(4, Promise::Yes(4)),
            case(
                3,
                Promise::No {
                    code: "number.odd".into(),
                },
            ),
            case(0, Promise::Nothing),
        ],
    );
}

#[test]
fn one_panic_lists_every_failed_case() {
    let result = std::panic::catch_unwind(|| {
        row_cases(
            &Even,
            &[
                case(4, Promise::Yes(5)),
                case(
                    3,
                    Promise::No {
                        code: "number.even".into(),
                    },
                ),
                case(2, Promise::Yes(2)),
            ],
        );
    });
    let message = result
        .expect_err("two cases fail")
        .downcast::<String>()
        .expect("the panic carries text");
    assert!(message.contains("even case 0: promised"), "{message}");
    assert!(message.contains("even case 1: promised"), "{message}");
    assert!(!message.contains("case 2"), "{message}");
}

#[test]
fn a_refusal_by_another_name_fails_the_case() {
    let other: FakeOperator<u32> = FakeOperator::no("someone-else", "x");
    let result = std::panic::catch_unwind(|| {
        row_cases(
            &FakeNamed(other),
            &[Case {
                given: 1,
                promised: Promise::No { code: "x".into() },
            }],
        );
    });
    assert!(result.is_err());
}

/// A fake whose refusal names another operator than its own name.
struct FakeNamed(FakeOperator<u32>);

impl Operator for FakeNamed {
    type Input = u32;
    type Yes = ();
    fn name(&self) -> &'static str {
        "named"
    }
    fn version(&self) -> u32 {
        1
    }
    fn decide(&self, input: &u32) -> Outcome<()> {
        self.0.decide(input)
    }
}

#[test]
fn fail_closed_accepts_a_no_and_refuses_a_yes() {
    row_fail_closed(&FakeOperator::<u32>::no("closed", "unreadable"), &1);
    row_fail_closed(&FakeOperator::<u32>::not_yet("closed", "unreadable"), &1);
    assert!(
        std::panic::catch_unwind(|| row_fail_closed(&FakeOperator::<u32>::yes("open"), &1))
            .is_err()
    );
}

#[test]
fn an_empty_table_is_refused() {
    assert!(std::panic::catch_unwind(|| row_cases(&Even, &[])).is_err());
}

#[test]
fn fail_closed_refuses_a_refusal_by_another_name() {
    let other = FakeNamed(FakeOperator::<u32>::no("someone-else", "x"));
    assert!(std::panic::catch_unwind(|| row_fail_closed(&other, &1)).is_err());
}
