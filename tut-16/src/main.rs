use tokio_stream::StreamExt;




#[tokio::main]
async fn main() {
    let a = [1,2,3,4,5];

    let mut s = tokio_stream::iter(a);

    while let Some(i) = s.next().await {
        println!("{}", i);
    }
}
