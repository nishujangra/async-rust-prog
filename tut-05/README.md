# Read Files Asynchronously

## Theory
- Disk I/O is slow. A blocking read (`std::fs`) freezes the worker thread, stalling other tasks on it.
- `tokio::fs` offers the same operations as `std::fs`, but `async`: you `.await` them and the runtime can run other tasks meanwhile.
- Under the hood, most OS file APIs are blocking, so Tokio runs them on a **dedicated blocking thread pool** (`spawn_blocking`) and wakes your task when done. It's non-blocking for *your task*, not truly async at the OS level.
- Async traits for I/O live in `tokio::io`: `AsyncReadExt` (adds `.read()`, `.read_to_string()`...) and `AsyncWriteExt`. They must be imported to call those methods.

## Walkthrough
```rust
let mut file = tokio::fs::File::open("hello.txt").await.unwrap();
let mut buff = vec![0; 1024];
let n = file.read(&mut buff).await.unwrap();
```
1. `File::open(...).await` — opens the file; returns `io::Result<File>`.
2. `mut file` — reading advances the file's cursor, so it needs `mut`.
3. `vec![0; 1024]` — a 1024-byte buffer to read into.
4. `read(&mut buff).await` — reads **up to** buffer size bytes and returns how many were read (`0` = end of file).
5. `String::from_utf8(buff)` — converts bytes to text; fails if bytes aren't valid UTF-8.

## Gotchas
- **`read` may return fewer bytes than the buffer holds.** Your code ignores the count (`let _ =`), so `buff` still has trailing `0` bytes, and the printed string includes them. Slice by the count:
  ```rust
  let n = file.read(&mut buff).await.unwrap();
  let content = String::from_utf8_lossy(&buff[..n]);
  ```
- Files over 1024 bytes are truncated by a single `read`. To read everything use `read_to_string`:
  ```rust
  let mut s = String::new();
  file.read_to_string(&mut s).await.unwrap();
  ```
  or the shortcut `tokio::fs::read_to_string("hello.txt").await`.
- `unwrap()` panics if `hello.txt` doesn't exist. The path is relative to where you run `cargo run` (the project folder).
