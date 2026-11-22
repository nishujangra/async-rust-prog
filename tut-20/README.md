# TaskTracker

## Theory
- Problem: you spawn many tasks and need to **wait until all of them finish** (e.g. during graceful shutdown). With plain `tokio::spawn` you'd have to collect every `JoinHandle` yourself.
- `TaskTracker` (from `tokio_util::task`) does the bookkeeping: it **counts running tasks** and lets you `wait()` for them all.
- Pairs with `CancellationToken` (tut-19): token says *stop*, tracker confirms *everyone has stopped*.

## Key methods
- `tracker.spawn(fut)`: like `tokio::spawn`, but the task is tracked. Returns a `JoinHandle`.
- `tracker.close()`: says "no more tasks will be added". Does not stop existing ones.
- `tracker.wait().await`: completes when the tracker is **closed AND empty**.
- `tracker.len()`, `is_empty()`, `is_closed()`: inspect state.

## Walkthrough
```rust
let task_tracker = TaskTracker::new();

for i in 0..5 {
    task_tracker.spawn(async move {
        println!("Task: {}", i);
    });
}

task_tracker.close();
task_tracker.wait().await;

println!("All tasks are finished");
```
1. Spawn 5 tracked tasks. `move` gives each its own copy of `i`.
2. `close()` marks the tracker as done accepting tasks.
3. `wait().await` suspends until all 5 are finished.
4. Prints `All tasks are finished` last.

Output (task order is not guaranteed):
```
Task: 0
Task: 3
Task: 1
Task: 2
Task: 4
All tasks are finished
```

## Why `close()` is required
- `wait()` doesn't return while the tracker is open, because a new task could still be added. Without `close()`, your program **hangs forever** at `wait()`.
- You can still `spawn` after `close()`; `close()` only changes when `wait()` is allowed to finish.
- `reopen()` undoes `close()`.

## vs. alternatives
| | How | Downside |
|---|---|---|
| Collect `JoinHandle`s | `for h in handles { h.await }` | manual bookkeeping; also gives each result |
| `JoinSet` (tokio) | `join_next().await` | tasks live in the set; good when you need results |
| `TaskTracker` | `close()` + `wait()` | no results, just completion; the tracker is cheap to clone and share |

## Notes
- The tracker is `Clone` (shared state), so tasks can spawn more tracked tasks.
- A panicked task still counts as finished.
- Also has `spawn_blocking`, `spawn_local` and `track_future` variants.
- Typical shutdown: on `ctrl_c`, `token.cancel()`, then `tracker.close()`, then `tracker.wait().await`.
