//! An order handed to a function is gone: PHP objects are handles, Rust values have one owner
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0382]: borrow of moved value: `order`
//! Fix: lend it with `&` — see examples/01-moved-value.rs
// expected-error: borrow of moved value: `order`

struct Order {
    id: u64,
    total: u32,
}

fn send_receipt(order: Order) {
    println!("receipt: {} UAH", order.total);
}

fn main() {
    let order = Order { id: 7, total: 450 };

    send_receipt(order);

    println!("order {} is done", order.id);
}
