use tokio::sync::oneshot;



#[tokio::main]
async fn main() {
    let (sender, reciever) = oneshot::channel();
    // let sender_cl = sender.clone();

    tokio::task::spawn(async move {
        sender.send("Hello from nishant").unwrap();
        // sender.send("Hello from nishant 2").unwrap();
    });

    let message = reciever.await.unwrap();
    println!("{}", message);
}
