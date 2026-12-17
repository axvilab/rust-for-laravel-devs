use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.uuid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("customer_email");
            table.string("status");
            table.text("note").nullable();
            table.timestamps();
            table.index(["user_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("order_items", |table| {
            table.id();
            table.foreign_uuid("order_id").constrained().cascade_on_delete();
            table.string("sku").length(64);
            table.integer("qty");
            table.decimal("unit_price", 12, 2);
        })
        .await
}
