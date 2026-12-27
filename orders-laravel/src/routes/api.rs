use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::orders;

pub fn routes(route: &mut Router) {
    route.prefix("/v1").middleware(Authenticate).group(|route| {
        route.get("/orders", orders::index);
        route.post("/orders", orders::store);
        route.get("/orders/{order}", orders::show);
        route.post("/orders/{order}/pay", orders::pay);
    });
}
