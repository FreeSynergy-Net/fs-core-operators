//! Rows: a check gives a list of findings (data), an unreadable input is a refusal.

use fs_core_operators::kit::{row_fail_closed, row_names_itself, row_pure};
use fs_core_operators::{Check, Operator, Outcome, Unchecked, findings};

/// Finds every odd number in a list; an empty list cannot be checked.
struct NoOdd;

impl Operator for NoOdd {
    type Input = Vec<u32>;
    type Yes = Vec<u32>;
    fn name(&self) -> &'static str {
        "no-odd"
    }
    fn version(&self) -> u32 {
        1
    }
    fn decide(&self, input: &Vec<u32>) -> Outcome<Vec<u32>> {
        if input.is_empty() {
            return Outcome::no("no-odd", "list.empty");
        }
        if input.first() == Some(&0) {
            return Outcome::Nothing;
        }
        Outcome::Yes(input.iter().copied().filter(|n| n % 2 == 1).collect())
    }
}

impl Check<u32> for NoOdd {}

#[test]
fn a_clean_input_is_an_empty_list_and_findings_are_data_not_refusals() {
    assert_eq!(findings(&NoOdd, &vec![2, 4]), Ok(Vec::new()));
    assert_eq!(findings(&NoOdd, &vec![1, 2, 3]), Ok(vec![1, 3]));
}

#[test]
fn an_unreadable_input_is_unchecked_never_a_panic() {
    let got = findings(&NoOdd, &Vec::new());
    assert!(matches!(got, Err(Unchecked::No(ref refusal)) if refusal.code == "list.empty"));
    row_fail_closed(&NoOdd, &Vec::new());
}

#[test]
fn a_check_is_total_pure_and_names_itself() {
    row_pure(&NoOdd, &vec![1, 2, 3]);
    row_names_itself(&NoOdd, &Vec::new());
}

#[test]
fn no_opinion_is_never_a_clean_empty_list() {
    assert_eq!(findings(&NoOdd, &vec![0, 2]), Err(Unchecked::NoOpinion));
    assert_ne!(findings(&NoOdd, &vec![0, 2]), Ok(Vec::new()));
}
