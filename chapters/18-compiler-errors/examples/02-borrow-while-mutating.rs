//! Borrow while mutating, fixed: read everything first, then change the order once

struct Order {
    prices: Vec<u32>,
    total: u32,
}

impl Order {
    fn add_to_total(&mut self, price: u32) {
        self.total += price;
    }
}

fn main() {
    let mut order = Order {
        prices: vec![100, 350],
        total: 0,
    };

    let sum = order.prices.iter().sum();
    order.add_to_total(sum);

    println!("total: {}", order.total);
}
