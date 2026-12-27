//! Two references in, one out: whose is it?
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0106]: missing lifetime specifier
//! Fix: name the lifetime — see examples/09-returned-reference.rs
// expected-error: error[E0106]: missing lifetime specifier

struct Order {
    id: u64,
    total: u32,
}

fn bigger(a: &Order, b: &Order) -> &Order {
    if a.total > b.total { a } else { b }
}

fn main() {
    let first = Order { id: 7, total: 450 };
    let second = Order { id: 8, total: 900 };

    println!("the bigger order: {}", bigger(&first, &second).id);
}
