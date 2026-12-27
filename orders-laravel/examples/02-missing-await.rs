//! Missing `.await`, fixed: the query runs, then `?` unpacks its result

use app::models::Order;
use laravel::prelude::*;
use laravel::str::Uuid;

async fn show(Params(id): Params<Uuid>) -> laravel::Result<Json<Order>> {
    let order = Order::find_or_fail(id).await?;

    Ok(Json(order))
}

fn main() {
    let _ = show;
}
