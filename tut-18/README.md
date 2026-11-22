# Detecting shutdown (Ctrl + C)

## Theory
- Pressing Ctrl+C makes the OS send the process a signal (**SIGINT** on Unix). By default it kills the program instantly, with no chance to clean up.
- `tokio::signal::ctrl_c()` returns a future that completes when Ctrl+C is received, so you can catch it and **shut down gracefully** (finish work, close connections, flush files).
- It's async: `.await` suspends only this task, other tasks keep running.

## Walkthrough
```rust
match tokio::signal::ctrl_c().await {
    Ok(_) => println!("Program shut down"),
    Err(_) => println!("Something went wrong"),
}
```
1. The program starts and waits at `ctrl_c().await`, doing nothing (no busy loop).
2. Press Ctrl+C: the future completes with `Ok(())`, so it prints `Program shut down` and `main` returns normally.
3. `Err` means the signal handler couldn't be installed (an I/O error), which is rare.

## Notes
- Once `ctrl_c()` has been called, Tokio installs a handler, so Ctrl+C no longer kills the process on its own. If you never await it, you must stop the program some other way.
- Real use: race it against your work with `select!` (tut-14):
  ```rust
  tokio::select! {
      _ = run_server() => {},
      _ = tokio::signal::ctrl_c() => println!("shutting down..."),
  }
  ```
  When `ctrl_c` wins, `run_server()` is dropped (cancelled) and you can run cleanup after.
- Common graceful-shutdown pattern: on signal, notify other tasks (`Notify` from tut-13, or a `broadcast`/`watch` channel), then wait for them to finish.
- Other signals (e.g. `SIGTERM`, sent by `kill` or Docker/systemd) need `tokio::signal::unix::signal(SignalKind::terminate())`. Unix only.
- The `signal` feature is required; `features = ["full"]` in your `Cargo.toml` already includes it.
