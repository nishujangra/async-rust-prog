# Write Files Asynchronously

## Theory
- Mirror of tut-05: `tokio::fs` + `AsyncWriteExt` give async versions of file writes, run on Tokio's blocking thread pool so other tasks keep running.
- Import `tokio::io::AsyncWriteExt` to get `.write()`, `.write_all()`, `.flush()`.
- Files work with **bytes** (`&[u8]`), so text must be converted: `"text".as_bytes()`.

## Walkthrough
```rust
let mut file = tokio::fs::File::create("hello.txt").await.unwrap();
file.write_all("Hello my name is nishant".as_bytes()).await.unwrap();
```
1. `File::create` — creates the file, or **truncates (erases)** it if it already exists.
2. `mut file` — writing advances the cursor, so it needs `mut`.
3. `write_all` — writes the *whole* buffer, looping until done.

## `write` vs `write_all`
- `write(buf)` may write only **part** of the buffer and returns how many bytes it wrote (you must loop).
- `write_all(buf)` keeps writing until every byte is written or an error occurs. Prefer it.

## Gotchas
- `let _ = file.write_all(...).await;` **silently ignores errors** (disk full, permission denied). Use `.unwrap()` or `?`.
- Tokio's `File` buffers internally; data may not be on disk when the file is dropped. Call `file.flush().await` before dropping to be safe.
- To append instead of overwrite, use `OpenOptions`:
  ```rust
  let mut file = tokio::fs::OpenOptions::new()
      .append(true).create(true).open("hello.txt").await.unwrap();
  ```
- Shortcut for one-shot writes: `tokio::fs::write("hello.txt", "text").await`.
