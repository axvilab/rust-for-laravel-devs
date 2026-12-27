//! The same handler with `#[axum::debug_handler]`: now the error names the type at fault
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0277]: the trait bound `AppError: IntoResponse` is not satisfied
//! Fix: `impl IntoResponse` for the error — see examples/08-handler-trait.rs
// expected-error: the trait bound `AppError: IntoResponse` is not satisfied
// check-with: cargo

use axum::{Router, extract::Path, routing::get};

enum AppError {
    NotFound,
}

#[axum::debug_handler]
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
