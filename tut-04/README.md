# Send and Receive data across Asynchronous Tasks

## Theory
- Instead of sharing state with `Arc<Mutex<T>>` (tut-03), tasks can **pass messages** through a channel.
- **mpsc** = multiple producer, single consumer: many `Sender`s, one `Receiver`.
- `mpsc::channel(10)` returns `(Sender, Receiver)`. `10` is the **buffer size** (bounded channel).
- `Sender` is cloneable (`sender.clone()`); `Receiver` is not, so only one task consumes. It must be `mut` because `recv` changes its state.

## Walkthrough of the code
```rust
let (sender, mut reciver) = mpsc::channel(10);
let sender1 = sender.clone();

tokio::spawn(async move { sender.send(1).await.unwrap(); });
tokio::spawn(async move { sender1.send(2).await.unwrap(); });

while let Some(message) = reciver.recv().await {
    println!("{:?}", message);
}
```
1. Clone the sender — one handle per producer task (same idea as cloning `Arc`).
2. `async move` moves each sender into its task, so each producer owns its handle.
3. `send(x).await` puts a value in the buffer; if full, it waits (backpressure). Returns `Err` if the receiver was dropped.
4. `recv().await` waits for a message and returns `Some(value)`, or `None` when the channel is closed.
5. The channel closes when **all** senders are dropped. Here both are moved into tasks and dropped when those finish, so the `while let` loop ends.
6. Order of `1` and `2` isn't guaranteed — it depends on which task runs first.

## Gotcha
- If you keep an original `sender` alive in `main` (not moved/dropped), `recv()` never returns `None` and the loop hangs forever.

## `std::sync::mpsc` vs `tokio::sync::mpsc`

| | `std::sync::mpsc` | `tokio::sync::mpsc` |
|---|---|---|
| Made for | OS threads | async tasks |
| `recv` | `recv()` **blocks the thread** | `recv().await` yields to the runtime |
| `send` | `send()` (unbounded) / blocks if `sync_channel(n)` is full | `send(x).await` waits when full |
| Create | `channel()` unbounded, `sync_channel(n)` bounded | `channel(n)` bounded, `unbounded_channel()` |
| Receiver | single consumer | single consumer |

- Blocking `std` `recv()` inside a task freezes a runtime worker thread and can stall other tasks. In async code use the tokio channel.
- Tokio's bounded channel gives **backpressure**: a fast producer awaits instead of filling memory.
- `std` channel is fine for plain threads (`std::thread::spawn`) with no runtime.
- Note: `std::sync::mpsc::channel()` takes no argument, so `channel(10)` only compiles with the tokio version.
