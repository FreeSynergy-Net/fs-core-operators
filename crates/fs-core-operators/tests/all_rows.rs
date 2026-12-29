//! Rows: `All` ordering, and Filter/Guard are Operators.

use fs_core_operators::kit::{FakeOperator, row_names_itself, row_pure};
use fs_core_operators::{All, Filter, Guard, Operator, Outcome, admits};

type Member = Box<dyn Operator<Input = u32, Yes = ()>>;

fn all(members: Vec<Member>) -> All<u32> {
    All::new("all", members)
}

fn yes(name: &str) -> Member {
    Box::new(FakeOperator::<u32>::yes(name))
}

#[test]
fn all_yes_when_every_member_says_yes() {
    assert_eq!(all(vec![yes("a"), yes("b")]).decide(&1), Outcome::Yes(()));
}

#[test]
fn all_returns_the_first_no_with_its_reason() {
    let members: Vec<Member> = vec![
        yes("a"),
        Box::new(FakeOperator::<u32>::no("b", "too-small")),
        Box::new(FakeOperator::<u32>::no("c", "other")),
    ];
    assert_eq!(all(members).decide(&1), Outcome::no("b", "too-small"));
}

#[test]
fn all_returns_the_first_not_yet_before_a_later_no() {
    let members: Vec<Member> = vec![
        Box::new(FakeOperator::<u32>::not_yet("a", "vote-open")),
        Box::new(FakeOperator::<u32>::no("b", "late")),
    ];
    assert_eq!(all(members).decide(&1), Outcome::not_yet("a", "vote-open"));
}

#[test]
fn all_skips_nothing_and_says_nothing_when_nobody_has_a_say() {
    let nothing: Member = Box::new(FakeOperator::<u32>::new("n", Outcome::Nothing));
    let only_nothing = all(vec![nothing]);
    assert_eq!(only_nothing.decide(&1), Outcome::Nothing);
    let nothing: Member = Box::new(FakeOperator::<u32>::new("n", Outcome::Nothing));
    assert_eq!(all(vec![nothing, yes("a")]).decide(&1), Outcome::Yes(()));
    assert_eq!(all(vec![]).decide(&1), Outcome::Nothing);
}

#[test]
fn all_nests_and_keeps_the_name_of_the_failing_member() {
    let inner: Member = Box::new(all(vec![
        yes("a"),
        Box::new(FakeOperator::<u32>::no("deep", "x")),
    ]));
    assert_eq!(
        all(vec![yes("b"), inner]).decide(&1),
        Outcome::no("deep", "x")
    );
}

struct Even;

impl Operator for Even {
    type Input = u32;
    type Yes = ();
    fn name(&self) -> &'static str {
        "even"
    }
    fn version(&self) -> u32 {
        1
    }
    fn decide(&self, input: &u32) -> Outcome<()> {
        if input.is_multiple_of(2) {
            Outcome::Yes(())
        } else {
            Outcome::no("even", "odd")
        }
    }
}

impl Filter for Even {}
impl Guard for Even {}

fn as_operator<O: Operator + ?Sized>(operator: &O) -> &str {
    operator.name()
}

fn as_filter<F: Filter + ?Sized>(filter: &F) -> &str {
    as_operator(filter)
}

#[test]
fn a_filter_and_a_guard_are_operators() {
    assert_eq!(as_filter(&Even), "even");
    assert_eq!(as_operator(&Even), "even");
}

#[test]
fn a_guard_admits_only_a_yes() {
    assert!(admits(&Even, &2));
    assert!(!admits(&Even, &3));
}

#[test]
fn kit_rows_hold_for_the_examples() {
    row_pure(&Even, &3);
    row_names_itself(&Even, &3);
    row_names_itself(&FakeOperator::<u32>::no("f", "c"), &1);
}
