

#[tokio::main]
async fn main() {
    match tokio::signal::ctrl_c().await {
        Ok(_) => println!("Program shut down"),
        Err(_) => println!("Something went wrong")
    }
}
