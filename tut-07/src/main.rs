use futures::SinkExt;
use tokio_util::codec::{FramedWrite, LinesCodec};


#[tokio::main]
async fn main() {
    let buff = Vec::new();
    let encoder = LinesCodec::new();

    let mut writer = FramedWrite::new(buff, encoder);

    writer.send("Hello").await.unwrap();
    writer.send("Nishant").await.unwrap();

    let buffer = writer.get_ref();
    let content = String::from_utf8(buffer.clone()).unwrap();

    println!("{}", content);
}
