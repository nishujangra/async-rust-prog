# Select

## Theory
- `tokio::select!` waits on **multiple futures at once** and runs the handler of the **first one to complete**. The others are **dropped (cancelled)**.
- Syntax: `pattern = future => handler,` for each branch.
- Compare with `tokio::join!` (tut-13): `join!` waits for **all**, `select!` waits for the **first**.
- Typical uses: race two operations, timeouts, cancellation/shutdown signals, handling several channels or events in one loop.

## Walkthrough
```rust
let task1 = tokio::spawn(async { sleep(3s).await; "hello" });
let task2 = tokio::spawn(async { sleep(2s).await; "nishant" });

select! {
    result = task1 => println!("{}", result.unwrap()),
    result = task2 => println!("{}", result.unwrap()),
}
```
1. Both tasks start running immediately via `spawn`.
2. `select!` polls both `JoinHandle`s concurrently.
3. `task2` finishes first (2s < 3s), so its branch runs and prints `nishant`.
4. `result` is `Result<&str, JoinError>` because awaiting a `JoinHandle` gives a `Result`, hence `unwrap()`.
5. `select!` returns; `main` ends.

Output after ~2s:
```
nishant
```

## Notes
- **Dropping a `JoinHandle` does not cancel the task.** `task1`'s handle is dropped, but the spawned task keeps running in the background. Here it just gets killed when `main` returns and the runtime shuts down. To really cancel it, call `task1.abort()`.
- Dropping a *plain future* (not spawned) in `select!` **does** cancel it at its current `.await`. Make sure the future is cancel-safe (no half-finished work lost).
- If several branches are ready at once, `select!` picks one **randomly** by default (fairness). Use `biased;` as the first line to check branches in order.
- Branches can have preconditions: `x = fut, if cond => ...`.
- An `else => ...` branch runs if all branches are disabled (e.g. a closed channel's `recv()` returned `None`).
- Common pattern in a loop:
  ```rust
  loop {
      select! {
          Some(msg) = rx.recv() => handle(msg),
          _ = shutdown.notified() => break,
      }
  }
  ```
