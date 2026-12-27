//! A lock taken before `.await` and still held after it, in an Axum handler
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error: future cannot be sent between threads safely
//! Fix: let the lock go before `.await` — see examples/10-held-across-await.rs
// expected-error: future cannot be sent between threads safely
// check-with: cargo

use std::sync::{Arc, Mutex};

use axum::{Router, extract::State, routing::post};

type Counter = Arc<Mutex<u32>>;

async fn send_receipt() {}

#[axum::debug_handler]
async fn pay(State(paid): State<Counter>) -> String {
    let mut paid = paid.lock().unwrap();
    *paid += 1;

    send_receipt().await;

    format!("paid orders: {paid}")
}

fn main() {
    let _app: Router = Router::new()
        .route("/pay", post(pay))
        .with_state(Counter::default());
}
