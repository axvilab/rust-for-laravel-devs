//! An `async fn` called like a PHP method: it returns a future, not the order
//!
//! DOES NOT COMPILE — on purpose.
//! Expected error: error[E0277]: the `?` operator can only be applied to values that implement `Try`
//! Fix: `.await` before the `?` — see examples/05-missing-await.rs
// expected-error: the `?` operator can only be applied to values that implement `Try`
// check-with: cargo

#[derive(Debug)]
struct NotFound;

async fn find_total(id: u64) -> Result<u32, NotFound> {
    if id == 7 { Ok(450) } else { Err(NotFound) }
}

#[tokio::main]
async fn main() -> Result<(), NotFound> {
    let total = find_total(7)?;

    println!("total: {total}");

    Ok(())
}
