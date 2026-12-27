//! An Axum handler whose error type can't become a response: the message doesn't say so
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0277]: the trait bound `fn(Path<u64>) -> ... {show}: Handler<_, _>` is not satisfied
//! Fix: `impl IntoResponse` for the error — see examples/08-handler-trait.rs.
//! `#[axum::debug_handler]` above the handler names the real cause: broken/08-handler-trait-debug.rs
// expected-error: Handler<_, _>` is not satisfied
// check-with: cargo

use axum::{Router, extract::Path, routing::get};

enum AppError {
    NotFound,
}

async fn show(Path(id): Path<u64>) -> Result<String, AppError> {
    if id == 7 {
        Ok("order 7".to_string())
    } else {
        Err(AppError::NotFound)
    }
}

fn main() {
    let _app: Router = Router::new().route("/orders/{id}", get(show));
}
