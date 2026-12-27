//! Returned reference, fixed: the result lives as long as both orders do

struct Order {
    id: u64,
    total: u32,
}

fn bigger<'a>(a: &'a Order, b: &'a Order) -> &'a Order {
    if a.total > b.total { a } else { b }
}

fn main() {
    let first = Order { id: 7, total: 450 };
    let second = Order { id: 8, total: 900 };

    println!("the bigger order: {}", bigger(&first, &second).id);
}
