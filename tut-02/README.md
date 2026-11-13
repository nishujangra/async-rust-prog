# Process Tasks Concurrently: spawn

## Theory
- `.await` on futures one after another is **sequential** — `hello().await; world().await;` makes `world` wait for `hello`.
- `tokio::spawn` hands a future to the runtime as an independent **task**; it runs concurrently with the current one.
- Returns a `JoinHandle<T>`. Awaiting it gives `Result<T, JoinError>` (error if the task panicked or was cancelled).
- Spawned tasks run even if you never await the handle, but if `main` exits first, they are dropped.
- Spawned future must be `'static` and `Send` (can't borrow local data; use `move` or `Arc`).

## Concurrency vs Parallelism
- Concurrency: many tasks make progress by interleaving at `.await` points.
- Parallelism: the multi-thread runtime may also run tasks on different threads simultaneously.
