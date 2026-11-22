use std::time::Duration;

use tokio::time::sleep;


#[tokio::main]
async fn main() {
    let result = tokio::time::timeout(Duration::from_secs(1), hello()).await;
    match result {
        Ok(_) => println!("Operation completed"),
        Err(_) => println!("Operation timed out"),
    };
}


async fn hello() {
    sleep(Duration::from_secs(2)).await;
    println!("Hello");
}