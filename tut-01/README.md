# Async Main Function

## Theory
- `async fn` returns a **Future** — a lazy state machine. Nothing runs until it is `.await`ed or polled.
- Rust has no built-in runtime, so something must poll futures. Tokio is that runtime (scheduler + I/O driver + timers).
- `main` can't be `async` by itself. `#[tokio::main]` rewrites it into a normal `main` that builds a runtime and calls `block_on` on your async body.

```rust
#[tokio::main]
async fn main() { hello().await; }
```

## Takeaways
- Calling `hello()` without `.await` does nothing.
- `.await` yields control to the runtime instead of blocking the thread.
