//! A status written as a string, the way you would in PHP; the column is an `OrderStatus`
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0277]: a `&str` can't update a `OrderStatus` column
//! Fix: `.status(OrderStatus::Paid)` — see src/models/order.rs
// expected-error: a `&str` can't update a `OrderStatus` column
// check-with: cargo

use app::models::Order;

async fn pay(order: &mut Order) -> laravel::Result<()> {
    order.update().status("payed").await?;

    Ok(())
}

fn main() {
    let _ = pay;
}
