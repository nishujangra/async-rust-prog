use tokio::{select, task, time::sleep};
use tokio_util::sync::CancellationToken;

use std::time::Duration;

#[tokio::main]
async fn main() {
    let token = CancellationToken::new();
    let token_clone = token.clone();

    let handle = tokio::task::spawn(async move {
        select! {
            _ = token_clone.cancelled() => println!("Cloned Token cancelled"),
            // _ = sleep(Duration::from_secs(100)) => println!("Sleep for 100 seconds"),
            _ = sleep(Duration::from_secs(5)) => println!("Sleep for 5 seconds"),
        };
    });


    task::spawn(async move {
        // sleep(Duration::from_secs(2)).await;
        sleep(Duration::from_secs(10)).await;
        println!("Cancel the token");
        token.cancel();
    });

    handle.await.unwrap();
}
