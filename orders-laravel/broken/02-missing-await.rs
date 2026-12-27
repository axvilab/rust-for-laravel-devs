//! `find_or_fail` without `.await`: a query that nobody has sent yet
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0277]: the `?` operator can only be applied to values that implement `Try`
//! Fix: `.await` before the `?` — see examples/02-missing-await.rs
// expected-error: the `?` operator can only be applied to values that implement `Try`
// check-with: cargo

use app::models::Order;
use laravel::prelude::*;
use laravel::str::Uuid;

async fn show(Params(id): Params<Uuid>) -> laravel::Result<Json<Order>> {
    let order = Order::find_or_fail(id)?;

    Ok(Json(order))
}

fn main() {
    let _ = show;
}
