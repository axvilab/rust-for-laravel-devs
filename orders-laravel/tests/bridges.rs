//! Where the language chapters meet Laravel Rust: a trait, an error and `async` in real code.

use app::models::{Order, OrderStatus, User};
use laravel::testing::prelude::*;

/// Traits: a mail is a type with one method, a recipient is anything with `Into<Address>`.
mod traits {
    use laravel::mail::{Address, Mailable, Message};

    pub struct Customer {
        pub name: String,
        pub email: String,
    }

    impl From<&Customer> for Address {
        fn from(customer: &Customer) -> Self {
            Address::new(&customer.email).with_name(&customer.name)
        }
    }

    pub struct Receipt {
        pub total: u32,
    }

    impl Mailable for Receipt {
        fn build(&self) -> laravel::Result<Message> {
            Ok(Message::new()
                .subject("Your receipt")
                .text(format!("Paid: {} UAH", self.total)))
        }
    }
}

#[laravel::test]
async fn a_receipt_goes_to_the_customer(_app: Application) -> laravel::Result<()> {
    let mail = laravel::mail::fake();
    let customer = traits::Customer {
        name: "Emma".to_string(),
        email: "emma@example.com".to_string(),
    };

    laravel::mail::to(&customer)
        .send(traits::Receipt { total: 450 })
        .await?;

    mail.assert_sent_to::<traits::Receipt>("emma@example.com");

    Ok(())
}

/// Errors: `None` becomes a 404, a rule of yours becomes a 409, and `?` carries both.
mod errors {
    use app::models::{Order, OrderStatus};
    use laravel::errors::Status;
    use laravel::prelude::*;
    use laravel::str::Uuid;

    #[derive(Debug, thiserror::Error, Status)]
    pub enum RefundError {
        #[error("order is {0:?}, only a paid one can be refunded")]
        #[status(409)]
        NotPaid(OrderStatus),
    }

    pub fn check(order: &Order) -> Result<(), RefundError> {
        match order.status {
            OrderStatus::Paid => Ok(()),
            other => Err(RefundError::NotPaid(other)),
        }
    }

    pub async fn refund(Params(id): Params<Uuid>) -> laravel::Result<Json<Order>> {
        let order = Order::find(id).await?.or_abort(404)?; // Option -> Result
        check(&order)?; // RefundError -> laravel::Error, through From

        Ok(Json(order))
    }
}

#[laravel::test]
async fn an_error_brings_its_own_status(_app: Application) -> laravel::Result<()> {
    let order = draft_order().await?;

    let missing = errors::refund(Params(laravel::str::Uuid::nil())).await;
    assert_eq!(missing.err().unwrap().status(), 404);

    let not_paid = errors::refund(Params(order.id)).await;
    assert_eq!(not_paid.err().unwrap().status(), 409);

    Ok(())
}

/// Async: two queries at once, `tokio::join!` with a `?` for both.
mod dashboard {
    use app::models::{Order, OrderStatus};
    use laravel::prelude::*;
    use laravel::task;
    use serde_json::{Value, json};

    pub async fn summary() -> laravel::Result<Json<Value>> {
        let (drafts, paid) = task::try_join!(
            Order::query().filter(Order::status.eq(OrderStatus::Draft)).count(),
            Order::query().filter(Order::status.eq(OrderStatus::Paid)).count(),
        )?;

        Ok(Json(json!({ "drafts": drafts, "paid": paid })))
    }
}

#[laravel::test]
async fn two_counts_run_together(_app: Application) -> laravel::Result<()> {
    draft_order().await?;

    let Json(summary) = dashboard::summary().await?;
    assert_eq!(summary, json!({ "drafts": 1, "paid": 0 }));

    Ok(())
}

async fn draft_order() -> laravel::Result<Order> {
    let user = User::factory().create().await?;

    laravel::model::create!(Order {
        user_id: user.id,
        customer_email: "emma@example.com",
        status: OrderStatus::Draft,
    })
    .await
}
