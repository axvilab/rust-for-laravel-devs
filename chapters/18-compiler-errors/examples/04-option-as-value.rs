//! `Option` as a value, fixed: the text goes out only when there is a phone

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

    if let Some(phone) = &customer.phone {
        send_sms(phone);
    }
}
