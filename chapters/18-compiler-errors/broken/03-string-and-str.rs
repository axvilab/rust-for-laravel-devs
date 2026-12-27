//! A literal is a `&str`, the field wants a `String`; PHP has one string type
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0308]: mismatched types ... expected `String`, found `&str`
//! Fix: `.to_string()` — see examples/03-string-and-str.rs
// expected-error: expected `String`, found `&str`

struct Customer {
    email: String,
}

fn main() {
    let customer = Customer {
        email: "emma@example.com",
    };

    println!("{}", customer.email);
}
