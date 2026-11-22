# CancellationToken

## Theory
- A **`CancellationToken`** (from `tokio_util::sync`) is a signal for **cooperative cancellation**: one place calls `cancel()`, and every task holding a clone is told to stop.
- Solves the graceful-shutdown problem from tut-18: how to tell *many* tasks to stop. Similar to `Notify` (tut-13), but purpose-built:
  - it is **sticky**: once cancelled, it stays cancelled, so tasks that check *later* still see it (a `Notify` can miss a signal in some cases)
  - it wakes **all** waiters, not just one
  - it supports **child tokens** (`token.child_token()`): cancelling the parent cancels children, not the other way round
- Cheap to `clone()`; all clones share the same state (like `Arc`).

## Key methods
- `token.cancel()`: marks cancelled and wakes every waiter.
- `token.cancelled().await`: future that completes when cancelled. Used inside `select!`.
- `token.is_cancelled()`: non-async check, handy inside loops.

## Walkthrough
```rust
let token = CancellationToken::new();
let token_clone = token.clone();

let handle = tokio::task::spawn(async move {
    select! {
        _ = token_clone.cancelled() => println!("Cloned Token cancelled"),
        _ = sleep(Duration::from_secs(5)) => println!("Sleep for 5 seconds"),
    };
});

task::spawn(async move {
    sleep(Duration::from_secs(10)).await;
    println!("Cancel the token");
    token.cancel();
});

handle.await.unwrap();
```
1. Clone the token, one handle for the worker and one for the canceller (each moved into its task).
2. The worker uses `select!` (tut-14) to race "token cancelled" against "5s of work". First one wins, the loser is dropped.
3. The canceller waits 10s, then calls `cancel()`.
4. `main` awaits only the worker's handle.

## What your current code prints
- The worker finishes first (5s < 10s), so it prints `Sleep for 5 seconds`.
- `main` returns right after the worker, so the runtime shuts down and **`Cancel the token` never prints**. The canceller task is killed mid-sleep.

Swap the timings to see cancellation win (your commented-out lines):
- canceller sleeps **2s**, worker sleeps 5s: prints `Cloned Token cancelled` after 2s, then `Cancel the token`.
  (Order: the canceller prints `Cancel the token` *before* calling `cancel()`.)

## Notes
- Cancellation is **cooperative**: the task must check or `select!` on the token. Nothing is forced to stop. Contrast with `JoinHandle::abort()` (tut-14), which cancels from outside at the next `.await`.
- Advantage over abort: the task can run cleanup code in the cancelled branch.
- Typical pattern, a worker loop:
  ```rust
  loop {
      select! {
          _ = token.cancelled() => break,
          job = rx.recv() => { /* handle job */ }
      }
  }
  ```
- Combine with tut-18: on `ctrl_c()`, call `token.cancel()` to shut down every task.
- `token.drop_guard()` cancels automatically when the guard is dropped.
