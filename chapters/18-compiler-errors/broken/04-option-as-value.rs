//! A nullable column used as if it always had a value
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0308]: mismatched types ... expected `&str`, found `&Option<String>`
//! Fix: say what happens without a phone — see examples/04-option-as-value.rs
// expected-error: expected `&str`, found `&Option<String>`

struct Customer {
    phone: Option<String>,
}

fn send_sms(phone: &str) {
    println!("sms to {phone}");
}

fn main() {
    let customer = Customer {
        phone: Some("+380501112233".to_string()),
    };

    send_sms(&customer.phone);
}
