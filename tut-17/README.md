# Running a portion of code asynchronously (manual runtime)

## Theory
- `#[tokio::main]` (tut-01) turns the **whole** `main` async. Sometimes you only want async in **one part** of a mostly synchronous program.
- Solution: build a Tokio **runtime** yourself and use `block_on` to run a future to completion from sync code.
- `block_on` **blocks the current thread** until the future finishes, bridging sync to async.
- This is exactly what `#[tokio::main]` desugars to, now written by hand.

## Walkthrough
```rust
fn main() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(hello());
}

async fn hello() {
    println!("Hello nishant");
}
```
1. `main` is a plain `fn`, not `async`.
2. `Builder::new_current_thread()` — runtime that runs all tasks on **the calling thread**.
3. `.enable_all()` — turns on the I/O and time drivers (needed for `sleep`, `fs`, networking). Without it, those panic.
4. `.build().unwrap()` — creates the `Runtime`. It returns `io::Result`, hence `unwrap`.
5. `.block_on(hello())` — drives the future until done, then returns its output.

## Runtime flavors
| | `new_current_thread()` | `new_multi_thread()` |
|---|---|---|
| Threads | only the calling thread | pool of worker threads (default: one per CPU) |
| `spawn` tasks run | interleaved on one thread | in parallel on workers |
| Use for | light/simple work, tests | most real apps |
| Equivalent attribute | `#[tokio::main(flavor = "current_thread")]` | `#[tokio::main]` |

## Notes
- Keep the `Runtime` in a variable to reuse it for several `block_on` calls, or to `spawn` background tasks. Dropping it shuts it down (and cancels its tasks).
  ```rust
  let rt = tokio::runtime::Runtime::new().unwrap(); // multi-thread, all drivers
  rt.block_on(async { /* ... */ });
  ```
- **Never call `block_on` from inside an async context** (e.g. inside a running task). It panics, because it would block a runtime thread.
- On a current-thread runtime, tasks only make progress while inside `block_on`.
- `rt.spawn(fut)` schedules a task from sync code without blocking; `rt.handle()` gives a cloneable `Handle` to spawn from other threads.
