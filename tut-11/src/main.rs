use std::time::Duration;

use tokio::time::interval;



#[tokio::main]
async fn main() {
    let mut interval = interval(Duration::from_secs(1));

    loop {
        interval.tick().await;

        hello().await;
    }
}


async fn hello() {
    println!("Hello");
}