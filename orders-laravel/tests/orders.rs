use app::models::{Order, OrderStatus, User};
use laravel::auth::PersonalAccessToken;
use laravel::testing::prelude::*;

fn body() -> serde_json::Value {
    json!({
        "customer_email": "emma@example.com",
        "items": [{ "sku": "SKU-1", "qty": 2, "unit_price": "100.00" }],
    })
}

#[laravel::test]
async fn an_order_is_created_and_paid_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/v1/orders")
        .acting_as(&user)
        .json(body())
        .await
        .assert_created()
        .assert_json_path("status", "draft")
        .assert_json_path("items.0.sku", "SKU-1");

    let order = Order::query().first_or_fail().await?;
    let pay = format!("/api/v1/orders/{}/pay", order.id);

    app.post(&pay)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("status", "paid");
    app.post(&pay)
        .acting_as(&user)
        .await
        .assert_status(422)
        .assert_json_path("message", "order is already Paid and cannot be changed");

    assert_eq!(order.fresh().await?.unwrap().status, OrderStatus::Paid);

    Ok(())
}

#[laravel::test]
async fn someone_elses_order_is_not_found(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    app.post("/api/v1/orders")
        .acting_as(&owner)
        .json(body())
        .await
        .assert_created();
    let order = Order::query().first_or_fail().await?;

    app.post(format!("/api/v1/orders/{}/pay", order.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_bad_item_names_its_field(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut bad = body();
    bad["items"][0]["qty"] = json!(0);

    app.post("/api/v1/orders")
        .acting_as(&user)
        .json(bad)
        .await
        .assert_status(422)
        .assert_invalid(&["items.0.qty"]);

    Ok(())
}

#[laravel::test]
async fn a_guest_is_refused(app: Application) {
    app.post("/api/v1/orders").json(body()).await.assert_unauthorized();
}

#[laravel::test]
async fn a_token_signs_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::create(&user, "phone").await?;

    app.get("/api/v1/orders")
        .token(token.plain_text())
        .await
        .assert_ok()
        .assert_json_path("total", 0);
    app.get("/api/v1/orders").token("wrong").await.assert_unauthorized();

    Ok(())
}
