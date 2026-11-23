# Async Rust with Tokio

Learning async Rust with [Tokio](https://tokio.rs), one small tutorial at a time. More tutorials will be added as I go. Each folder is a standalone cargo project with its own README covering the theory.

## Tutorials

| # | Topic | Concept |
|---|-------|---------|
| [tut-01](tut-01) | Async main function | Futures, runtime, `#[tokio::main]` |
| [tut-02](tut-02) | Process tasks concurrently | `tokio::spawn`, `JoinHandle` |
| [tut-03](tut-03) | Shared state | `Arc<Mutex<T>>`, `move`, deref |
| [tut-04](tut-04) | Message passing | `mpsc` channels, `std` vs `tokio` |
| [tut-05](tut-05) | Read files asynchronously | `tokio::fs`, `AsyncReadExt` |
| [tut-06](tut-06) | Write files asynchronously | `AsyncWriteExt`, `write_all` |
| [tut-07](tut-07) | Framing (write) | `FramedWrite`, `LinesCodec`, `Sink` |
| [tut-08](tut-08) | Framing (read) | `FramedRead`, `Decoder`, `Stream` |
| [tut-09](tut-09) | Sleep | `tokio::time::sleep` vs `std::thread::sleep` |
| [tut-10](tut-10) | Timeout | `tokio::time::timeout`, cancellation |
| [tut-11](tut-11) | Ticker | `interval`, `MissedTickBehavior` |
| [tut-12](tut-12) | Custom future | `Future`, `poll`, `Waker` |
| [tut-13](tut-13) | Signal between tasks | `Notify`, `join!` |
| [tut-14](tut-14) | Race futures | `select!` |
| [tut-15](tut-15) | One-time message | `oneshot` channel |
| [tut-16](tut-16) | Streams | `Stream`, `StreamExt`, `tokio-stream` |
| [tut-17](tut-17) | Manual runtime | `Builder`, `block_on`, runtime flavors |
| [tut-18](tut-18) | Graceful shutdown | `signal::ctrl_c` |
| [tut-19](tut-19) | Cancel tasks cooperatively | `CancellationToken`, `select!` |
| [tut-20](tut-20) | Wait for many tasks | `TaskTracker`, `close`, `wait` |
| [tut-21](tut-21) | Testing async code | `#[tokio::test]`, paused time |
| [tut-22](tut-22) | Build a mini runtime | executor, `Waker`, `ArcWake` |
| [tut-23](tut-23) | One-time async init | `OnceCell`, `get_or_init` |

## Run

```bash
cd tut-01
cargo run
```

## Resources

- [Tokio tutorial](https://tokio.rs/tokio/tutorial)
- [Async Book](https://rust-lang.github.io/async-book/)
