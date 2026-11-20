use futures::StreamExt;
use tokio_util::codec::{FramedRead, LinesCodec};


#[tokio::main]
async fn main() {
    let data = "hello\nnishu".as_bytes();

    let decoder = LinesCodec::new();

    let mut reader = FramedRead::new(data, decoder);

    let a = reader.next().await.unwrap().unwrap(); // first line
    let b = reader.next().await.unwrap().unwrap(); // second line

    println!("{}", a);
    println!("{}", b);
}
