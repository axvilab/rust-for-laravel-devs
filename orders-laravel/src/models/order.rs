use laravel::errors::Status;
use laravel::model::{HasMany, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Draft,
    Paid,
    Cancelled,
}

#[model]
pub struct Order {
    pub id: Uuid,
    pub user_id: i64,
    pub customer_email: String,
    pub status: OrderStatus,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub items: HasMany<OrderItem>,
}

#[model]
pub struct OrderItem {
    pub id: i64,
    pub order_id: Uuid,
    pub sku: String,
    pub qty: i32,
    pub unit_price: Decimal,
}

#[derive(Debug, thiserror::Error, Status)]
#[status(422)]
pub enum OrderError {
    #[error("order is already {0:?} and cannot be changed")]
    NotEditable(OrderStatus),
    #[error("cannot pay an empty order")]
    Empty,
}

impl Order {
    /// Needs the order's items loaded.
    pub async fn pay(&mut self) -> laravel::Result<()> {
        if self.status != OrderStatus::Draft {
            return Err(OrderError::NotEditable(self.status).into());
        }
        if self.items.is_empty() {
            return Err(OrderError::Empty.into());
        }

        self.update().status(OrderStatus::Paid).await?;

        Ok(())
    }
}
