//! Held across `.await`, fixed: the lock lives only inside the block

use std::sync::{Arc, Mutex};

use axum::{Router, extract::State, routing::post};

type Counter = Arc<Mutex<u32>>;

async fn send_receipt() {}

#[axum::debug_handler]
async fn pay(State(counter): State<Counter>) -> String {
    let paid = {
        let mut paid = counter.lock().unwrap();
        *paid += 1;
        *paid
    };

    send_receipt().await;

    format!("paid orders: {paid}")
}

fn main() {
    let _app: Router = Router::new()
        .route("/pay", post(pay))
        .with_state(Counter::default());

    println!("the router is built");
}
