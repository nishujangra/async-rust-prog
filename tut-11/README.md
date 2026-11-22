# Ticker

## Theory
- `tokio::time::interval(period)` creates an `Interval` that fires **repeatedly** at a fixed period (a "ticker").
- `interval.tick().await` waits until the next tick. It is non-blocking, so other tasks run meanwhile.
- The **first tick completes immediately**; later ticks come every `period`.
- Good for periodic work: heartbeats, polling, metrics, cleanup jobs.

## `interval` vs `sleep` in a loop
| | `sleep` in a loop | `interval` |
|---|---|---|
| Period measured | after the work finishes (work time adds up, so it **drifts**) | from a fixed schedule (compensates for work time) |
| Example | work 200ms + sleep 1s = 1.2s cycle | work 200ms, next tick still at 1s mark |

## Walkthrough
```rust
let mut interval = interval(Duration::from_secs(1));
loop {
    interval.tick().await;
    hello().await;
}
```
1. `mut interval` — `tick` updates the internal schedule, so it needs `mut`.
2. `tick().await` — returns immediately the first time, then once per second.
3. `hello().await` — the periodic work; prints `Hello` at 0s, 1s, 2s, ...
4. `loop` never ends, so stop with Ctrl+C.

## Notes
- If the work takes **longer than the period**, ticks are missed. Behavior is set by `MissedTickBehavior`: `Burst` (default, catch up quickly), `Delay`, or `Skip`.
  ```rust
  interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
  ```
- `interval` panics if the period is zero.
- Pair with `tokio::spawn` to run a ticker in the background, or `select!` to combine it with other events.
- Related: `interval_at(start, period)` to delay the first tick.
