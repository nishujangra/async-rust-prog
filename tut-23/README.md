# OnceCell

## Theory
- A **`OnceCell<T>`** is a container that can be **set only once**. After that it always hands out the same value.
- `tokio::sync::OnceCell` is the **async** version of `std::cell::OnceCell` / `std::sync::OnceLock`: its initializer can be an `async fn`, so you can `.await` inside it (open a DB connection, load config, call an API).
- Typical use: **lazy, one-time initialization of a shared resource**, such as a global DB pool.
- Thread/task safe: if many tasks call `get_or_init` at the same time, **only one runs the initializer**. The others wait and then get its result.

## Key methods
- `OnceCell::const_new()`: `const` constructor, so it can live in a `static`.
- `get_or_init(async_fn).await`: returns `&T`. Runs the initializer only if the cell is empty.
- `get()`: `Option<&T>` without initializing.
- `set(value)`: sets directly; errors if already set.

## Walkthrough
```rust
static DB: OnceCell<i32> = OnceCell::const_new();

async fn db() -> i32 {
    println!("init");
    10
}

async fn get_db() -> &'static i32 {
    println!("get");
    DB.get_or_init(db).await
}
```
1. `static DB` is a global, empty cell. It needs `const_new()` because statics are built at compile time.
2. `db()` is the initializer. It returns the value to store.
3. `get_db()` asks for the value. The first call runs `db()` and stores `10`. Later calls skip it.
4. It returns `&'static i32` because the reference points into a `static`.

`main` calls `get_db()` three times, so the output is:
```
get
init      <- only once
get
get
a: 10
b: 10
c: 10
```
`get` prints every call, `init` only on the first.

## Notes
- `get_or_init` takes the **function** (`db`), not a call (`db()`). It only calls it if needed. For a closure, use `|| async { ... }`.
- If the initializer panics, the cell stays empty and the next caller tries again. For fallible init, use `get_or_try_init`, which stores nothing on `Err`.
- Why not `std::sync::OnceLock`? Its init closure is **sync**, so you can't `.await` in it. Blocking inside an async runtime is bad (tut-09).
- Why not `lazy_static`/`LazyLock`? Same reason: sync init only.
- The value is shared by reference. For mutation, make `T` something like `Mutex<...>` (tut-03).
