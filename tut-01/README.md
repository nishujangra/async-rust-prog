# Async Main Function

## Theory
- `async fn` returns a **Future** — a lazy state machine. Nothing runs until it is `.await`ed or polled.
- Rust has no built-in runtime, so something must poll futures. Tokio is that runtime (scheduler + I/O driver + timers).
- `main` can't be `async` by itself. `#[tokio::main]` rewrites it into a normal `main` that builds a runtime and calls `block_on` on your async body.

```rust
#[tokio::main]
async fn main() { hello().await; }
```

## `#[tokio::main]`
- An **attribute macro**: it runs at compile time and rewrites the function it is attached to.
- It is a convenience so you don't set up the runtime by hand.
- Default runtime is **multi-threaded**. For a single thread: `#[tokio::main(flavor = "current_thread")]`.

## Desugaring
**Desugaring** = expanding convenient syntax ("sugar") into the plainer code the compiler actually sees. `async fn` and `#[tokio::main]` are both sugar.

What you write:
```rust
#[tokio::main]
async fn main() {
    hello().await;
}
```

What it desugars to (roughly):
```rust
fn main() {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            hello().await;
        })
}
```

- `block_on` blocks the real `main` thread until the async block finishes — this is the bridge from sync to async.
- Similarly, `async fn hello() -> T` desugars to `fn hello() -> impl Future<Output = T>`.
- To see the real expansion: `cargo expand` (needs `cargo install cargo-expand`).

## Takeaways
- Calling `hello()` without `.await` does nothing.
- `.await` yields control to the runtime instead of blocking the thread.
