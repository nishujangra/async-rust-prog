# Shared State: Mutex

## Theory
- Tasks may run on different threads, so shared data needs thread-safe ownership and access control.
- **`Arc<T>`** — atomic reference counter. Lets multiple owners share one value across threads (`Rc` is not `Send`). `Arc::clone` only bumps the count.
- **`Mutex<T>`** — allows one accessor at a time. `.lock()` returns a guard; the lock is released when the guard is dropped.
- Combine them: `Arc<Mutex<T>>` = shared, mutable state.
- `Arc` alone gives shared *read-only* access; `Mutex` provides the mutation.

## Why together?
- `Mutex` alone has a single owner — it can't be handed to multiple tasks (spawned tasks need owned, `'static` data).
- `Arc` alone lets many tasks own the value, but only read it.
- `Arc` = *who owns it* (many), `Mutex` = *who can change it* (one at a time). You need both for shared mutable state across tasks.

```rust
let data = Arc::new(Mutex::new(10));
let d = Arc::clone(&data);
tokio::spawn(async move { *d.lock().unwrap() += 1; });
```

## Cloning an `Arc` — effect on the original
- `Arc::clone(&data)` does **not** copy the inner value. It creates another pointer to the *same* allocation and increments the reference count.
- So a change made through the clone **is visible through the original** (and every other clone).
- The data is freed only when the count hits 0 (all clones dropped).

```rust
let data = Arc::new(Mutex::new(10));
let d = Arc::clone(&data);          // count = 2, same Mutex

*d.lock().unwrap() += 1;            // mutate via clone
println!("{}", *data.lock().unwrap()); // 11 — original sees it
println!("{}", Arc::strong_count(&data)); // 2
```

- Contrast: cloning the inner value (`Mutex<i32>` isn't `Clone`, but a plain `i32` or `Vec` is) makes an independent copy — changes would **not** affect the original.
- `Arc::clone` is cheap (atomic increment), so cloning one per task is the norm.

## Why use the clone inside `spawn`, not the original?

```rust
let a = Arc::new(Mutex::new(10));
let a_clone = Arc::clone(&a);
tokio::spawn(async move { *a_clone.lock().unwrap() += 1; });
```

- **Borrowing `a` is rejected:** `spawn` needs a `'static` future. A borrow like `&a` may outlive `main`'s scope, so the compiler errors.
- **Moving `a` itself works, but costs you `a`:** `async move` would transfer ownership into the task, so `a` is gone in `main` (`use of moved value`). Other tasks and `main` could no longer use it.
- **In a loop it fails outright:** the first iteration moves `a`; the second has nothing left to move.
- **Clone = one extra owner per task:** each task gets its own `Arc` handle, the original `a` stays valid, and all handles point to the same `Mutex`.
- It isn't about permission to edit `a` — the data is the same either way. It's about **ownership of the handle**, which Rust tracks so the value is freed exactly once.

## The `*` (deref) operator
- `.lock().unwrap()` returns a `MutexGuard<T>`, not the value itself — it's a smart pointer to the data.
- `*guard` dereferences it to reach the inner `T`, needed to **assign or modify**: `*d.lock().unwrap() += 1;`
- Reading/method calls often work without `*` thanks to auto-deref (e.g. `guard.push(1)` on a `Vec`).
- The guard is dropped at the end of the statement/scope, which unlocks the mutex.

## The `move` keyword
- `async move { ... }` (or `move ||`) makes the block **take ownership** of the variables it uses, instead of borrowing them.
- `tokio::spawn` needs a `'static` future — a borrow of a local would dangle if the task outlives the function, so the compiler rejects it without `move`.
- Pattern: clone the `Arc` first, then `move` the clone into the task. Each task owns its own handle; the original stays usable.

```rust
let d = Arc::clone(&data);
tokio::spawn(async move { /* d is owned here */ });
// `data` is still usable; `d` was moved into the task
```

## Line breakdown

```rust
tokio::spawn(async move { *d.lock().unwrap() += 1; });
```

1. `tokio::spawn(...)` — runs the async block as an independent task on the runtime.
2. `async move { ... }` — creates the future; `move` transfers ownership of `d` (the `Arc` clone) into it.
3. `d.lock()` — waits until the mutex is free, then locks it. Returns `Result<MutexGuard, PoisonError>`.
4. `.unwrap()` — takes the guard out of the `Result` (panics if the mutex was poisoned by a panicking holder).
5. `*` — derefs the guard to the inner integer.
6. `+= 1` — mutates the value in place.
7. End of statement — the guard is dropped, so the lock is released.

## Gotchas
- Don't hold a `std::sync::Mutex` guard across an `.await` — it's not `Send` and can deadlock. Keep the critical section short, or use `tokio::sync::Mutex` if you must hold it across `.await`.
