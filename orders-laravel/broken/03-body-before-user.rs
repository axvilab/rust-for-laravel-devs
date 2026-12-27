//! The validated body before the user: a handler reads the body last
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0277]: this function can't handle requests
//! Fix: `Authenticated(user)` first, `Valid(input)` last — see src/http/handlers/orders.rs.
//! `#[debug_handler]` names the argument: broken/03-body-before-user-debug.rs
// expected-error: this function can't handle requests
// check-with: cargo

use app::http::handlers::orders::StoreOrder;
use app::models::User;
use laravel::prelude::*;

async fn store(Valid(input): Valid<StoreOrder>, user: Authenticated<User>) -> String {
    format!("{} orders for {}", user.name, input.customer_email)
}

fn routes(route: &mut Router) {
    route.post("/orders", store);
}

fn main() {
    let _ = routes;
}
