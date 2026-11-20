# FramedRead

## Theory
- Counterpart of tut-07: `FramedWrite` turns messages into bytes, `FramedRead` turns a **byte stream back into messages**.
- A byte stream has no boundaries; a `Decoder` (from `tokio_util::codec`) finds where each frame ends and yields it as a typed item.
- `FramedRead<R, D>` wraps any `AsyncRead` (file, TCP socket, `&[u8]`) and exposes it as a **`Stream`** of messages.
- `LinesCodec` splits on `\n` and yields each line as a `String` (newline stripped).
- `Stream` is the async version of `Iterator`: you call `.next().await` instead of `.next()`.

## Walkthrough
```rust
let data = "hello\nnishu".as_bytes();
let mut reader = FramedRead::new(data, LinesCodec::new());

let a = reader.next().await.unwrap().unwrap(); // "hello"
let b = reader.next().await.unwrap().unwrap(); // "nishu"
```
1. `&[u8]` implements `AsyncRead`, so a byte slice works as an in-memory source (handy for testing).
2. `FramedRead::new(source, codec)` pairs the source with the decoder.
3. `next()` comes from `futures::StreamExt`, so import it.
4. Each `next().await` returns `Option<Result<String, LinesCodecError>>`:
   - outer `Option`: `None` = stream ended
   - inner `Result`: `Err` = decode/IO error
   
   Hence the two `unwrap()`s.
5. `mut reader` — polling the stream changes its internal buffer state.

Output:
```
hello
nishu
```

## Notes
- The last line `nishu` has no trailing `\n`, yet it is still returned: at end of input the decoder emits the remaining bytes as a final frame.
- A third `next().await` returns `None`, and the two `unwrap()`s would panic. In real code loop instead:
  ```rust
  while let Some(line) = reader.next().await {
      println!("{}", line.unwrap());
  }
  ```
- Reading and writing: `FramedWrite` (Sink) ↔ `FramedRead` (Stream); `Framed` combines both for one socket.
- Needs `futures` and `tokio-util` (both already in your `Cargo.toml`).
