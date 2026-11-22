# Notify

## Theory
- `tokio::sync::Notify` is a basic **signal between tasks**: one task waits, another wakes it. No data is sent (unlike an `mpsc` channel in tut-04).
- Waiting: `notify.notified().await` suspends the task (non-blocking) until notified.
- Signaling:
  - `notify_one()` wakes **one** waiting task
  - `notify_waiters()` wakes **all** currently waiting tasks
- Built on the same `Waker` mechanism you saw in tut-12.
- Share it between tasks with `Arc<Notify>` (same reason as `Arc<Mutex<T>>` in tut-03: multiple owners).

## Walkthrough
```rust
let notify = Arc::new(Notify::new());
let notify_clone = notify.clone();

let waiter = task::spawn(async move {
    println!("wait for notification");
    notify_clone.notified().await;
    println!("Received a notification");
});

let sender = task::spawn(async move {
    sleep(Duration::from_secs(2)).await;
    println!("Sending the notification");
    notify.notify_one();
});

let _ = tokio::join!(waiter, sender);
```
1. Clone the `Arc` so each task owns a handle to the same `Notify`.
2. `waiter` prints, then suspends at `notified().await`.
3. `sender` sleeps 2s, prints, then calls `notify_one()`.
4. `waiter` wakes and prints `Received a notification`.
5. `tokio::join!` waits for **both** tasks to finish, so `main` doesn't exit early.

Output:
```
wait for notification
(2s pause)
Sending the notification
Received a notification
```

## Notes
- **Permit behavior:** if `notify_one()` is called *before* anyone waits, `Notify` stores one **permit**, and the next `notified().await` returns immediately. So a notification isn't lost (up to one stored). `notify_waiters()` stores no permit.
- `tokio::join!` runs the futures concurrently and returns when all complete. Here it receives the `JoinHandle`s, so it yields their `Result`s (ignored with `let _`).
- Your commented-out version used `thread::park()` to keep `main` alive. That blocks the runtime thread and is a hack, `join!` (or awaiting the handles) is the right way.
- Use `Notify` for "something happened" signals; use a channel when you need to send values.
