use tokio::io::AsyncWriteExt;


#[tokio::main]
async fn main() {
    let mut file = tokio::fs::File::create("hello.txt").await.unwrap();
    
    let _ = file.write_all("Hello my name is nishant".as_bytes()).await;
}
