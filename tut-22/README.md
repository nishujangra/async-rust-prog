# Build a MiniTokio

## Theory
- A runtime (executor) is simpler than it looks: it's a **queue of tasks** plus a loop that **polls** them.
- Tying together earlier tuts:
  - `Future::poll` returning `Ready`/`Pending` and the `Waker` (tut-12)
  - a channel as the queue (tut-04)
  - `Arc<Mutex<T>>` for shared task state (tut-03)
- Core idea:
  1. Each spawned future is wrapped in a **`Task`** and put on a queue.
  2. The executor takes a task and polls it.
  3. `Ready`: the task is finished, drop it.
  4. `Pending`: keep the future inside the task. When its **waker** fires, the task is **pushed back onto the queue** and polled again.

## The pieces
| Type | Role |
|---|---|
| `MiniTokio` | the runtime: holds the queue's `Receiver` and a `Sender` to add tasks |
| `Task` | a spawned future plus a `Sender` clone so it can re-queue itself |
| `TaskFuture` | holds `Option<Pin<Box<dyn Future + Send>>>`; `None` once the task is done |
| `ArcWake` impl | defines what `wake()` does: send the task back onto the queue |

## Walkthrough
**`spawn`**
```rust
let task = Arc::new(Task { task_future: Mutex::new(task_future), sender: self.sender.clone() });
self.sender.send(task).unwrap();
```
- The future is boxed and pinned (`Pin<Box<dyn Future>>`) because different futures have different sizes and `poll` requires a pinned future.
- `Send + 'static` bounds are needed because the task is shared and lives beyond the call, just like `tokio::spawn`.
- Wrapped in `Arc<Task>` so the queue, the waker and the executor can all hold it.

**`wake`**
```rust
impl ArcWake for Task {
    fn wake_by_ref(arc_self: &Arc<Self>) {
        arc_self.sender.send(arc_self.clone()).unwrap();
    }
}
```
- `futures::task::ArcWake` turns an `Arc<Task>` into a `Waker`. Waking = re-queue myself.

**`run`**
```rust
while let Ok(task) = self.queue.recv() {
    let mut task_future = task.task_future.lock().unwrap();
    if let Some(mut future) = task_future.future.take() {
        let waker = waker_ref(&task);
        let cx = &mut Context::from_waker(&waker);
        if future.as_mut().poll(cx).is_pending() {
            task_future.future = Some(future);
        }
    }
}
```
1. Block until a task is on the queue.
2. Lock the task and `take()` the future out of it.
3. Build a `Waker` from the task, wrap in a `Context`, and `poll`.
4. `Pending`: put the future back so a later wake can poll it again. `Ready`: it isn't put back, so the task is done.

## Notes
- The `Mutex` is there to give `Task` interior mutability while being `Sync`. Only one thread polls, but `Arc<Task>` must be `Send + Sync` for the waker.
- **Your program never exits.** `MiniTokio` itself holds a `Sender`, so the channel never closes and `recv()` blocks forever once the queue is empty. `hello` prints, then the program hangs (Ctrl+C to stop). Real runtimes track the number of live tasks or drop the sender to know when to stop.
- This mini runtime has **no timer or I/O driver**: `sleep` and sockets wouldn't work, since nothing would wake those tasks. Only wakers that fire from your own code or threads (like the `Delay` in tut-12) would.
- It is **single-threaded** and uses the **std** channel, which is fine since it's a plain thread, not a task (see tut-04).
- Needs the `futures` crate for `ArcWake` and `waker_ref`.
