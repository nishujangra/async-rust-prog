# FramedWrite

## Theory
- Raw I/O (`AsyncWrite`/`AsyncRead`) is a **stream of bytes** with no message boundaries. Two `write`s may arrive as one chunk, or one message may arrive split.
- **Framing** = turning that byte stream into discrete messages (frames), e.g. by newline, length prefix, or delimiter.
- A **codec** (`tokio_util::codec`) defines how to do it:
  - `Encoder` — message → bytes
  - `Decoder` — bytes → message
- `FramedWrite<W, E>` wraps any `AsyncWrite` (file, TCP socket, `Vec<u8>`) with an encoder, and exposes it as a **`Sink`** of messages.
- `LinesCodec` frames by `\n`: each string sent gets a newline appended.

## Walkthrough
```rust
let mut writer = FramedWrite::new(Vec::new(), LinesCodec::new());
writer.send("Hello").await.unwrap();
writer.send("Nishant").await.unwrap();
```
1. `Vec<u8>` as the destination — it implements `AsyncWrite`, so it works as an in-memory "file" (handy for testing).
2. `FramedWrite::new(dest, codec)` — pairs the destination with the encoder.
3. `send(msg).await` — encodes the message (adds `\n`) and writes it. `send` comes from `futures::SinkExt`, so that trait must be imported.
4. `get_ref()` — borrows the inner writer so you can inspect the bytes.

Output:
```
Hello
Nishant
```

## Notes
- Needs extra crates: `tokio-util` (with the `codec` feature) and `futures`.
- `Sink` is the write-side counterpart of `Stream`; `FramedRead` is the reading counterpart (decodes bytes into messages).
- `send` flushes after each item. For many items, `feed` + one `flush` is faster.
- `get_ref()` returns `&Vec<u8>`, hence the `.clone()` before `from_utf8`. Use `into_inner()` to take ownership instead.
