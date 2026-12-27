//! Missing `.await`, fixed: first wait for the result, then unpack it

#[derive(Debug)]
struct NotFound;

async fn find_total(id: u64) -> Result<u32, NotFound> {
    if id == 7 { Ok(450) } else { Err(NotFound) }
}

#[tokio::main]
async fn main() -> Result<(), NotFound> {
    let total = find_total(7).await?;

    println!("total: {total}");

    Ok(())
}
