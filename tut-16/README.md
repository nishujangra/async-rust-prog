# Stream

## Theory
- A **`Stream`** is the async version of an `Iterator`: a sequence of values that arrive **over time**, where getting the next one may need to wait.
- Compare:
  | | `Iterator` | `Stream` |
  |---|---|---|
  | Next item | `next()` | `next().await` |
  | Ends with | `None` | `None` |
  | Blocks thread while waiting | yes | no, yields to the runtime |
- Under the hood the trait method is `poll_next` (like `poll` for futures in tut-12): returns `Ready(Some(item))`, `Ready(None)` (done) or `Pending`.
- You already met streams: `FramedRead` (tut-08) and `Interval` are streams of messages/ticks.
- `Stream` isn't in `std` yet. The trait lives in the `futures` crate; `tokio-stream` provides Tokio-friendly helpers.

## Walkthrough
```rust
use tokio_stream::StreamExt;

let a = [1, 2, 3, 4, 5];
let mut s = tokio_stream::iter(a);

while let Some(i) = s.next().await {
    println!("{}", i);
}
```
1. `tokio_stream::iter(a)` turns any `IntoIterator` into a stream that is always ready.
2. `StreamExt` must be imported to get `.next()` (and the adapters below).
3. `mut s` — polling advances the stream's state.
4. `while let Some(i) = s.next().await` — loop until the stream yields `None`.
5. Prints `1` to `5`.

## Notes
- `StreamExt` adapters mirror iterator ones: `map`, `filter`, `take`, `collect`, `fold`, `timeout`, etc.
  ```rust
  let evens: Vec<_> = tokio_stream::iter(1..=10).filter(|x| x % 2 == 0).collect().await;
  ```
- Streams are **lazy**: nothing happens until polled via `next().await` or `collect().await`.
- There is no `for x in stream` syntax. Use `while let ... next().await`.
- Wrappers turn Tokio types into streams: `ReceiverStream` (mpsc), `IntervalStream`, `BroadcastStream`, `UnboundedReceiverStream`.
- `StreamExt` exists in both `futures` and `tokio-stream`. Import only one into a scope to avoid ambiguity.
