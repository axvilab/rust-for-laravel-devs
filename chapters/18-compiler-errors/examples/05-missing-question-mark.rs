//! Missing `?`, fixed: the number comes out, or the error goes up

use std::num::ParseIntError;

fn total(qty: &str) -> Result<u32, ParseIntError> {
    let qty = qty.parse::<u32>()?;

    Ok(qty * 100)
}

fn main() {
    println!("{:?}", total("3"));
}
