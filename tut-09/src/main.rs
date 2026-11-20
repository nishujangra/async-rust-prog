use std::time::Duration;

use tokio::time::sleep;


#[tokio::main]
async fn main() {
    println!("Hello, world!"); 

    sleep(Duration::new(2, 0)).await;

    println!("After sleep");
}
