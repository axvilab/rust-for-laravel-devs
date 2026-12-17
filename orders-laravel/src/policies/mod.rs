use laravel::auth::{Access, policy};

use crate::models::{Order, User};

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    /// Someone else's order looks exactly like a missing one: 404, not 403.
    pub fn view(user: &User, order: &Order) -> Access {
        if user.id == order.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
