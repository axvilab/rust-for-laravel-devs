//! Missing derive, fixed: `Serialize` is written by the macro

use serde::Serialize;

#[derive(Serialize)]
struct Order {
    id: u64,
    total: u32,
}

fn main() -> Result<(), serde_json::Error> {
    let order = Order { id: 7, total: 450 };

    println!("{}", serde_json::to_string(&order)?);

    Ok(())
}
