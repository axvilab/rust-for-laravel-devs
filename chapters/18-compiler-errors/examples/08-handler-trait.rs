//! The `Handler` error, fixed: `AppError` knows how to become a response

use axum::{
    Router,
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};

enum AppError {
    NotFound,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::NotFound => StatusCode::NOT_FOUND.into_response(),
        }
    }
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

    println!("the router is built");
}
