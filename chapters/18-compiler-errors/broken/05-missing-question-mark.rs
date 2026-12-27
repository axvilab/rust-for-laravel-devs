//! A result used as a number: nothing is thrown, the error is inside the value
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0369]: cannot multiply `Result<u32, ParseIntError>` by `{integer}`
//! Fix: one `?` — see examples/05-missing-question-mark.rs
// expected-error: error[E0369]: cannot multiply `Result<u32, ParseIntError>`

use std::num::ParseIntError;

fn total(qty: &str) -> Result<u32, ParseIntError> {
    let qty = qty.parse::<u32>();

    Ok(qty * 100)
}

fn main() {
    println!("{:?}", total("3"));
}
