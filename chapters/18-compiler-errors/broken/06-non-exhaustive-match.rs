//! A new status, and a `match` that doesn't know about it
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0004]: non-exhaustive patterns: `Status::Refunded` not covered
//! Fix: an arm for the new status — see examples/06-non-exhaustive-match.rs
// expected-error: non-exhaustive patterns: `Status::Refunded` not covered

enum Status {
    Draft,
    Paid,
    Refunded,
}

fn label(status: Status) -> &'static str {
    match status {
        Status::Draft => "waiting for payment",
        Status::Paid => "paid",
    }
}

fn main() {
    for status in [Status::Draft, Status::Paid, Status::Refunded] {
        println!("{}", label(status));
    }
}
