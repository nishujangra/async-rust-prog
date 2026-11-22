# Time out

## Theory
- `tokio::time::timeout(duration, future)` wraps a future and races it against a timer.
- Returns a future whose output is `Result<T, Elapsed>`:
  - `Ok(value)` — the inner future finished in time
  - `Err(Elapsed)` — time ran out first
- On timeout the inner future is **dropped (cancelled)**. In async Rust, dropping a future stops it at its current `.await` point; the rest of its code never runs.
- Useful for network calls, DB queries, or anything that could hang.

## Walkthrough
```rust
let result = tokio::time::timeout(Duration::from_secs(1), hello()).await;
match result {
    Ok(_) => println!("Operation completed"),
    Err(_) => println!("Operation timed out"),
};
```
`hello()` sleeps for 2s but the limit is 1s, so:
1. At 1s the timer wins, `hello()` is dropped.
2. `result` is `Err(Elapsed)`, so it prints `Operation timed out`.
3. `"Hello"` is **never printed**, since `hello()` was cancelled at its `sleep(...).await`.

Change the timeout to 3s and you get `Hello` then `Operation completed`.

## Notes
- `Ok(_)` only says the future finished. It carries the future's return value (`()` here). If the inner future itself returns a `Result`, you get `Result<Result<T, E>, Elapsed>`, so handle both layers.
- Cancellation only happens at `.await` points. Blocking code (e.g. `std::thread::sleep`) can't be interrupted by a timeout.
- Side effects done before the cancelled `.await` stay done, so don't assume all-or-nothing.
- Related: `timeout_at(Instant, fut)` for an absolute deadline, and `tokio::select!` for racing arbitrary futures.
