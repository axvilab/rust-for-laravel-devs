//! A summary returned as JSON, fixed: `Serialize` is derived

use laravel::prelude::*;
use serde::Serialize;

#[derive(Serialize)]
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
