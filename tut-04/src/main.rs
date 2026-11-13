// use std::sync::mpsc; // for OS level threads

use std::println;

use tokio::sync::mpsc; // for async tasks spawn by tokio



#[tokio::main]
async fn main() {
    // mpsc channel: multiple producer single consumer
    let (sender, mut reciver) = mpsc::channel(10); // tuple of 2 values, sender and reciver

    let sender1 = sender.clone();

    tokio::spawn(async move {
        sender.send(1).await.unwrap();
    });

    tokio::spawn(async move {
        sender1.send(2).await.unwrap();
    });

    while let Some(message) = reciver.recv().await {
        println!("{:?}", message);
    }
}
