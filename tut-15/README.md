# One shot channel

## Theory
- `tokio::sync::oneshot` is a channel that carries **exactly one value**, from one sender to one receiver.
- `oneshot::channel()` returns `(Sender<T>, Receiver<T>)`. No buffer size (unlike `mpsc::channel(10)` in tut-04).
- Typical uses: return a result from a spawned task, reply to a request ("response channel"), one-time signals.

## Compared to `mpsc`
| | `mpsc` | `oneshot` |
|---|---|---|
| Values | many | exactly one |
| Senders | many (`clone`) | one, **not cloneable** |
| `send` | `async`, `.await` | **sync**, consumes the sender |
| Receive | `recv().await` in a loop | `receiver.await` (the receiver *is* a future) |

## Walkthrough
```rust
let (sender, reciever) = oneshot::channel();

tokio::task::spawn(async move {
    sender.send("Hello from nishant").unwrap();
});

let message = reciever.await.unwrap();
println!("{}", message);
```
1. Create the pair. The type `T` is inferred from what you send (`&str`).
2. `async move` moves `sender` into the task (it's not `Clone`, so it must move).
3. `send(value)` takes `self` by value, so the sender is **used up**: sending twice won't compile.
4. `reciever.await` waits for the value. It returns `Result<T, RecvError>`.
5. Prints `Hello from nishant`.

## Why your commented lines don't work
- `sender.clone()` — `oneshot::Sender` doesn't implement `Clone`; only one sender exists.
- A second `sender.send(...)` — `send` consumes the sender, so it's a "use of moved value" error. One channel, one message.

## Error cases
- `sender.send(v)` returns `Result<(), T>`: `Err(v)` gives the value **back** if the receiver was dropped. Hence `.unwrap()`.
- `receiver.await` returns `Err(RecvError)` if the sender was dropped without sending.
- `send` is not `async` because it never waits (no buffer to fill), so it can be called from sync code too.
- `receiver.try_recv()` checks without waiting; `receiver.close()` signals the sender to stop.
