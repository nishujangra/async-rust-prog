

fn main() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(hello());
}



async fn hello() {
    println!("Hello nishant");
}