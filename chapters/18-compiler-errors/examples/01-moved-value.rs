//! Moved value, fixed: the function borrows the order

struct Order {
    id: u64,
    total: u32,
}

fn send_receipt(order: &Order) {
    println!("receipt: {} UAH", order.total);
}

fn main() {
    let order = Order { id: 7, total: 450 };

    send_receipt(&order);

    println!("order {} is done", order.id);
}
