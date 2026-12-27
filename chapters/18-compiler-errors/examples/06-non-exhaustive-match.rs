//! Non-exhaustive match, fixed: every status has its own arm, no `_`

enum Status {
    Draft,
    Paid,
    Refunded,
}

fn label(status: Status) -> &'static str {
    match status {
        Status::Draft => "waiting for payment",
        Status::Paid => "paid",
        Status::Refunded => "money returned",
    }
}

fn main() {
    for status in [Status::Draft, Status::Paid, Status::Refunded] {
        println!("{}", label(status));
    }
}
