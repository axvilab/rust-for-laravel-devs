//! The same handler with `#[debug_handler]`: now the error names the argument
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0277]: `Valid<StoreOrder>` can't come before a handler's last argument
//! Fix: `Authenticated(user)` first, `Valid(input)` last — see src/http/handlers/orders.rs
// expected-error: can't come before a handler's last argument
// check-with: cargo

use app::http::handlers::orders::StoreOrder;
use app::models::User;
use laravel::prelude::*;
use laravel::routing::debug_handler;

#[debug_handler]
async fn store(Valid(input): Valid<StoreOrder>, user: Authenticated<User>) -> String {
    format!("{} orders for {}", user.name, input.customer_email)
}

fn routes(route: &mut Router) {
    route.post("/orders", store);
}

fn main() {
    let _ = routes;
}
