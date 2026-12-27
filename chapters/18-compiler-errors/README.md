# 10 compiler errors every Laravel developer meets

Code for this chapter of the book. Every example is a separate program in `examples/`.

```bash
cargo run -p ch18-compiler-errors --example 01-moved-value
# without Rust installed:
docker run --rm -v "$PWD":/w -w /w rust:1-bookworm cargo run -p ch18-compiler-errors --example 01-moved-value
```

Run the commands from the repository root.

## Examples from the text

| Example | What it shows | Run |
|---|---|---|
| [`01-moved-value`](examples/01-moved-value.rs) | Moved value, fixed: the function borrows the order | `cargo run -p ch18-compiler-errors --example 01-moved-value` |
| [`02-borrow-while-mutating`](examples/02-borrow-while-mutating.rs) | Borrow while mutating, fixed: read everything first, then change the order once | `cargo run -p ch18-compiler-errors --example 02-borrow-while-mutating` |
| [`03-string-and-str`](examples/03-string-and-str.rs) | `String` and `&str`, fixed: the struct gets its own `String` | `cargo run -p ch18-compiler-errors --example 03-string-and-str` |
| [`04-option-as-value`](examples/04-option-as-value.rs) | `Option` as a value, fixed: the text goes out only when there is a phone | `cargo run -p ch18-compiler-errors --example 04-option-as-value` |
| [`05-missing-await`](examples/05-missing-await.rs) | Missing `.await`, fixed: first wait for the result, then unpack it | `cargo run -p ch18-compiler-errors --example 05-missing-await` |
| [`05-missing-question-mark`](examples/05-missing-question-mark.rs) | Missing `?`, fixed: the number comes out, or the error goes up | `cargo run -p ch18-compiler-errors --example 05-missing-question-mark` |
| [`06-non-exhaustive-match`](examples/06-non-exhaustive-match.rs) | Non-exhaustive match, fixed: every status has its own arm, no `_` | `cargo run -p ch18-compiler-errors --example 06-non-exhaustive-match` |
| [`07-missing-derive`](examples/07-missing-derive.rs) | Missing derive, fixed: `Serialize` is written by the macro | `cargo run -p ch18-compiler-errors --example 07-missing-derive` |
| [`08-handler-trait`](examples/08-handler-trait.rs) | The `Handler` error, fixed: `AppError` knows how to become a response | `cargo run -p ch18-compiler-errors --example 08-handler-trait` |
| [`09-returned-reference`](examples/09-returned-reference.rs) | Returned reference, fixed: the result lives as long as both orders do | `cargo run -p ch18-compiler-errors --example 09-returned-reference` |
| [`10-held-across-await`](examples/10-held-across-await.rs) | Held across `.await`, fixed: the lock lives only inside the block | `cargo run -p ch18-compiler-errors --example 10-held-across-await` |

## Intentionally broken examples

`broken/` holds code that the book shows as a compile error. Cargo does not build these files.
The header of each file states the expected error and the fix.
To check that they really fail, and with exactly that error:

```bash
./scripts/check-broken.sh 18
rustc --edition 2024 chapters/18-compiler-errors/broken/01-moved-value.rs   # see the compiler message
```

| File | What it shows | Expected error |
|---|---|---|
| [`01-moved-value.rs`](broken/01-moved-value.rs) | An order handed to a function is gone: PHP objects are handles, Rust values have one owner | error[E0382]: borrow of moved value: `order` |
| [`02-borrow-while-mutating.rs`](broken/02-borrow-while-mutating.rs) | Changing `$this` inside `foreach ($this->items ...)`: normal in PHP, two borrows in Rust | error[E0502]: cannot borrow `order` as mutable because it is also borrowed as immutable |
| [`03-string-and-str.rs`](broken/03-string-and-str.rs) | A literal is a `&str`, the field wants a `String`; PHP has one string type | error[E0308]: mismatched types ... expected `String`, found `&str` |
| [`04-option-as-value.rs`](broken/04-option-as-value.rs) | A nullable column used as if it always had a value | error[E0308]: mismatched types ... expected `&str`, found `&Option<String>` |
| [`05-missing-await.rs`](broken/05-missing-await.rs) | An `async fn` called like a PHP method: it returns a future, not the order | error[E0277]: the `?` operator can only be applied to values that implement `Try` |
| [`05-missing-question-mark.rs`](broken/05-missing-question-mark.rs) | A result used as a number: nothing is thrown, the error is inside the value | error[E0369]: cannot multiply `Result<u32, ParseIntError>` by `{integer}` |
| [`06-non-exhaustive-match.rs`](broken/06-non-exhaustive-match.rs) | A new status, and a `match` that doesn't know about it | error[E0004]: non-exhaustive patterns: `Status::Refunded` not covered |
| [`07-missing-derive.rs`](broken/07-missing-derive.rs) | `json_encode($order)` works on any object; a struct has to say that it can become JSON | error[E0277]: the trait bound `Order: serde::Serialize` is not satisfied |
| [`08-handler-trait.rs`](broken/08-handler-trait.rs) | An Axum handler whose error type can't become a response: the message doesn't say so | error[E0277]: the trait bound `fn(Path<u64>) -> ... {show}: Handler<_, _>` is not satisfied |
| [`08-handler-trait-debug.rs`](broken/08-handler-trait-debug.rs) | The same handler with `#[axum::debug_handler]`: now the error names the type at fault | error[E0277]: the trait bound `AppError: IntoResponse` is not satisfied |
| [`09-returned-reference.rs`](broken/09-returned-reference.rs) | Two references in, one out: whose is it? | error[E0106]: missing lifetime specifier |
| [`10-held-across-await.rs`](broken/10-held-across-await.rs) | A lock taken before `.await` and still held after it, in an Axum handler | error: future cannot be sent between threads safely |
