//! Changing `$this` inside `foreach ($this->items ...)`: normal in PHP, two borrows in Rust
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0502]: cannot borrow `order` as mutable because it is also borrowed as immutable
//! Fix: finish reading, then change — see examples/02-borrow-while-mutating.rs
// expected-error: cannot borrow `order` as mutable because it is also borrowed as immutable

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

    for price in &order.prices {
        order.add_to_total(*price);
    }

    println!("total: {}", order.total);
}
