// use std::thread;

use std::{sync::Arc, time::Duration};

use tokio::{sync::Notify, task, time::sleep};




#[tokio::main]
async fn main() {
    let notify = Arc::new(Notify::new());
    let notify_clone = notify.clone();

    // task::spawn(async move {
    //     println!("wait for notification");
    //     notify_clone.notified().await;
    //     println!("Recieved a notification");
    // });

    // task::spawn(async move {
    //     sleep(Duration::from_secs(2)).await;
    //     notify.notify_one();
    //     println!("Sending the notification");
    // });

    // thread::park();

        let waiter = task::spawn(async move {
        println!("wait for notification");
        notify_clone.notified().await;
        println!("Received a notification");
    });

    let sender = task::spawn(async move {
        sleep(Duration::from_secs(2)).await;
        println!("Sending the notification");
        notify.notify_one();
    });

    let _ = tokio::join!(waiter, sender);
}
