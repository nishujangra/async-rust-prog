# Test Async Functions

## Theory
- A normal `#[test]` fn is synchronous, so it can't use `.await`. Async code needs a runtime to poll its futures.
- `#[tokio::test]` is to tests what `#[tokio::main]` (tut-01) is to `main`: an attribute macro that wraps your async test body in a runtime and `block_on`s it.
- Each test gets its **own fresh runtime**, so tests don't share tasks or state.

## Walkthrough
```rust
async fn add_one(x: i32) -> i32 {
    x + 1
}

#[tokio::test]
async fn test_add_one() {
    let result = add_one(1).await;
    assert_eq!(result, 2);
}
```
1. `add_one` is a plain async fn that returns a future.
2. `#[tokio::test]` lets the test fn be `async` and use `.await`.
3. `assert_eq!` checks the awaited value as in any normal test.

Run with:
```bash
cargo test
```

## Desugaring (roughly)
```rust
#[test]
fn test_add_one() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let result = add_one(1).await;
            assert_eq!(result, 2);
        })
}
```

## Notes
- **Default flavor is `current_thread`** (unlike `#[tokio::main]`, which is multi-threaded). For a multi-threaded runtime:
  ```rust
  #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
  ```
- Needs the `macros` and `rt` features. `features = ["full"]` covers them.
- Without the attribute, `#[test] async fn` **won't compile**, since the test harness can't run a future by itself.
- **Paused time:** `#[tokio::test(start_paused = true)]` makes `sleep`/`timeout`/`interval` (tut-09, 10, 11) auto-advance instantly, so tests with long waits run fast. Needs the `test-util` feature (included in `full`).
- A panic or failed `assert!` inside the async body fails the test as usual.
- `main` here is just a stub. The test works without running `main`.
