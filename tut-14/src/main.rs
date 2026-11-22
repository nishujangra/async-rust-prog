use std::time::Duration;

use tokio::{select, time::sleep};



#[tokio::main]
async fn main() {
    let task1 = tokio::spawn(async {
        sleep(Duration::from_secs(3)).await;
        "hello"
    });

    let task2 = tokio::spawn(async {
        sleep(Duration::from_secs(2)).await;
        "nishant"
    });

    select! {
        result = task1 => println!("{}", result.unwrap()),
        result = task2 => println!("{}", result.unwrap()),
    }
}
