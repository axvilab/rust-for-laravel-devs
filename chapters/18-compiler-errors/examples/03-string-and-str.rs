//! `String` and `&str`, fixed: the struct gets its own `String`

struct Customer {
    email: String,
}

fn main() {
    let customer = Customer {
        email: "emma@example.com".to_string(),
    };

    println!("{}", customer.email);
}
