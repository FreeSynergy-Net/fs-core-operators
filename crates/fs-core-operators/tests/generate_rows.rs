//! Rows: a generator gives bytes with a digest and a media type; no opinion is not an empty file; a refusal names the operator.

use fs_core_operators::kit::{row_fail_closed, row_names_itself, row_pure};
use fs_core_operators::{Generate, Generated, Operator, Outcome, Ungenerated, generated};

/// Writes the text of a number as bytes; zero has nothing to make; a number over 9 cannot be written.
struct Digits;

impl Operator for Digits {
    type Input = u32;
    type Yes = Generated;
    fn name(&self) -> &'static str {
        "digits"
    }
    fn version(&self) -> u32 {
        1
    }
    fn decide(&self, input: &u32) -> Outcome<Generated> {
        if *input == 0 {
            return Outcome::Nothing;
        }
        if *input > 9 {
            return Outcome::no("digits", "number.too-big");
        }
        Outcome::Yes(Generated::new(
            input.to_string().into_bytes(),
            format!("count:{input}"),
            "text/plain",
        ))
    }
}

impl Generate for Digits {}

#[test]
fn a_generator_gives_bytes_a_digest_and_a_media_type() {
    let got = generated(&Digits, &7).expect("a result");
    assert_eq!(got.bytes, b"7");
    assert_eq!(got.digest, "count:7");
    assert_eq!(got.media_type, "text/plain");
}

#[test]
fn nothing_to_make_is_ungenerated_never_an_empty_file() {
    assert_eq!(generated(&Digits, &0), Err(Ungenerated::Nothing));
}

#[test]
fn a_refused_input_is_a_refusal_that_names_the_operator() {
    let got = generated(&Digits, &10);
    assert!(matches!(got, Err(Ungenerated::No(ref refusal)) if refusal.code == "number.too-big"));
    row_fail_closed(&Digits, &10);
    row_names_itself(&Digits, &10);
}

#[test]
fn a_generator_is_pure() {
    row_pure(&Digits, &5);
}

/// A generator that says yes with no bytes.
struct Empty;

impl Operator for Empty {
    type Input = u32;
    type Yes = Generated;
    fn name(&self) -> &'static str {
        "empty"
    }
    fn version(&self) -> u32 {
        1
    }
    fn decide(&self, _input: &u32) -> Outcome<Generated> {
        Outcome::Yes(Generated::new(Vec::new(), "count:0", "text/plain"))
    }
}

impl Generate for Empty {}

#[test]
fn a_yes_with_no_bytes_is_nothing_never_an_empty_file() {
    assert_eq!(generated(&Empty, &1), Err(Ungenerated::Nothing));
}
