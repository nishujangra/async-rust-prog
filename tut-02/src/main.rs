use std::time::Duration;
use tokio::time::sleep;


#[tokio::main]
async fn main() {
    // this way hello will block world until sleep
    // hello().await;
    // world().await;

    let handle = tokio::spawn(async {
        hello().await;
    });
    world().await;

    // let _ = handle.await;
    handle.await.unwrap();
}

async fn hello() {
    println!("hello babe");

    sleep(Duration::new(2, 0)).await; // secs, nanos

    println!("bye babes");
}

async fn world() {
    sleep(Duration::new(1, 0)).await;
    println!("world");
}