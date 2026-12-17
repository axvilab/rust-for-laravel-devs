use laravel::http::Created;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::models::{Order, OrderItem, OrderStatus, User};
use crate::policies::OrderPolicy;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreOrder {
    #[validate(required, email)]
    pub customer_email: String,
    #[validate(max_length(500))]
    pub note: Option<String>,
    #[validate(max_items(50))]
    pub items: Vec<StoreItem>,
}

#[laravel::input(fills = OrderItem)]
pub struct StoreItem {
    #[validate(required, max_length(64))]
    pub sku: String,
    #[validate(between(1, 1000))]
    pub qty: i32,
    #[validate(min_value(0), decimal(0, 2))]
    pub unit_price: Decimal,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Paginator<Order>>> {
    let orders = Order::query()
        .filter(Order::user_id.eq(user.id))
        .with(Order::items)
        .order_by(Order::created_at.desc())
        .paginate(20)
        .await?;

    Ok(Json(orders))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreOrder>,
) -> laravel::Result<Created<Order>> {
    let order = create!(Order {
        user_id: user.id,
        customer_email: input.customer_email,
        note: input.note,
        status: OrderStatus::Draft,
        items: input.items.into_iter().map(|item| OrderItem::create().fill(item)),
    })
    .await?;

    Ok(Created(order))
}

pub async fn show(user: Authenticated<User>, mut order: Order) -> laravel::Result<Json<Order>> {
    user.authorize(OrderPolicy::view, &order).await?;
    order.load(Order::items).await?;

    Ok(Json(order))
}

pub async fn pay(user: Authenticated<User>, mut order: Order) -> laravel::Result<Json<Order>> {
    user.authorize(OrderPolicy::view, &order).await?; // someone else's -> 404
    order.load(Order::items).await?;
    order.pay().await?; // already paid or empty -> 422

    Ok(Json(order))
}
