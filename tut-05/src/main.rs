use tokio::io::AsyncReadExt;


#[tokio::main]
async fn main() {
    let mut file = tokio::fs::File::open("hello.txt").await.unwrap();

    let mut buff = vec![0; 1024]; 

    let _ = file.read(&mut buff).await.unwrap();

    let content = String::from_utf8(buff).unwrap();
    println!("{}", content);
}
