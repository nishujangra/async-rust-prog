# Sleep

## Theory
- `tokio::time::sleep(duration)` returns a **future** that completes after the duration. It pauses *this task* only.
- It is **non-blocking**: `.await` yields to the runtime, so other tasks keep running on the thread (see tut-02, where `world` ran while `hello` slept).
- Tokio's timer driver tracks deadlines and wakes the task when time is up.

## `tokio::time::sleep` vs `std::thread::sleep`
| | `std::thread::sleep` | `tokio::time::sleep` |
|---|---|---|
| Blocks | the whole OS thread | only the current task |
| Needs `.await` | no | yes |
| In async code | avoid: stalls other tasks on that worker | correct choice |

## Walkthrough
```rust
println!("Hello, world!");
sleep(Duration::new(2, 0)).await;
println!("After sleep");
```
1. Prints immediately.
2. `sleep(...)` creates the future; `.await` suspends the task for 2 seconds.
3. Prints after the delay.

## Notes
- `Duration::new(secs, nanos)`; friendlier constructors: `Duration::from_secs(2)`, `from_millis(500)`.
- Like every future, `sleep(...)` does nothing unless awaited (`sleep(d);` without `.await` is a no-op, and the compiler warns).
- Sleep is at least the given duration, not exact — the task resumes when the runtime next gets to it.
- Related: `tokio::time::timeout`, `interval`, and `sleep_until(Instant)`.
