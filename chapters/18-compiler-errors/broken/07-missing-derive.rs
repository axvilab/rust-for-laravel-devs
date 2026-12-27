//! `json_encode($order)` works on any object; a struct has to say that it can become JSON
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0277]: the trait bound `Order: serde::Serialize` is not satisfied
//! Fix: `#[derive(Serialize)]` — see examples/07-missing-derive.rs
// expected-error: the trait bound `Order: serde::Serialize` is not satisfied
// check-with: cargo

struct Order {
    id: u64,
    total: u32,
}

fn main() -> Result<(), serde_json::Error> {
    let order = Order { id: 7, total: 450 };

    println!("{}", serde_json::to_string(&order)?);

    Ok(())
}
