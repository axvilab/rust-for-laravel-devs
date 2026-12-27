//! A summary struct returned as JSON, but nobody said how it becomes JSON
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0277]: this function can't handle requests
//! Fix: `#[derive(Serialize)]` on `Summary` — see examples/04-json-without-serialize.rs
// expected-error: this function can't handle requests
// check-with: cargo

use laravel::prelude::*;

struct Summary {
    orders: u32,
}

async fn summary() -> Json<Summary> {
    Json(Summary { orders: 3 })
}

fn routes(route: &mut Router) {
    route.get("/summary", summary);
}

fn main() {
    let _ = routes;
}
