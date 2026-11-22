# Delay (Implementing a Future by hand)

## Theory
- An `async fn` compiles to a type implementing the **`Future`** trait. Here we write that type ourselves to see what `.await` really does.
- A future has one method:
  ```rust
  fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>
  ```
- `Poll` has two states:
  - `Poll::Ready(value)` — done, here's the output
  - `Poll::Pending` — not done yet; **I promise to wake you when I am**
- The runtime (executor) calls `poll`. If `Pending`, the task is parked and **not polled again until woken**. No busy-waiting.
- The **`Waker`** (from `cx.waker()`) is the handle used to tell the executor "poll this task again". Calling `waker.wake()` re-schedules the task.
- `Pending` without arranging a wake-up = the task hangs forever.

## Walkthrough
```rust
struct Delay { when: Instant }

impl Future for Delay {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.when < Instant::now() {
            Poll::Ready(())
        } else {
            let waker = cx.waker().clone();
            let when = self.when;
            thread::spawn(move || {
                sleep(when - Instant::now());
                waker.wake()
            });
            Poll::Pending
        }
    }
}
```
1. `main` builds `Delay { when: now + 2s }` and `.await`s it, so the runtime polls it.
2. First `poll`: deadline not reached, so clone the waker and start a helper **OS thread** that sleeps until `when`, then calls `wake()`.
3. Return `Pending` — the task yields; the runtime is free to run other tasks.
4. After 2s the thread calls `wake()`; the runtime polls again.
5. Now `when < now`, so `Ready(())` and `.await` finishes, printing `Hello world`.

## Why `move` and `clone`?
- The thread outlives `poll`, so it can't borrow `cx` or `self`. We clone the `Waker` (cheap, `Send`) and copy `when` (`Instant` is `Copy`), then `move` them in.

## Notes / improvements
- Spawning a thread per `poll` is wasteful, and a future may be polled **more than once** before ready (spurious wakeups, or `select!`), spawning extra threads each time. A real timer (like Tokio's) uses one shared timer driver.
- The waker the executor gave you may change between polls; correct code stores/updates the latest waker instead of assuming the first one.
- `std::thread::sleep` is fine here because it runs on its own helper thread, **not** on a runtime worker. Never use it directly inside an `async` fn.
- This is exactly what `tokio::time::sleep` does for you, just with a shared timer instead of a thread per delay.
