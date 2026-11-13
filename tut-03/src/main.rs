use std::sync::Arc; // Arc: thread-safe atomic reference

use tokio::sync::Mutex; 
// use std::sync::Mutex;

#[tokio::main]
async fn main() {
    let a = Arc::new(Mutex::new(10));

    let a_clone = Arc::clone(&a);

    let handle = tokio::spawn(async move {
        // *a_clone.lock().unwrap() += 1; // mutex lock // mutex from std::sync 

        *a_clone.lock().await += 1; // mutex from tokio
    });

    handle.await.unwrap();

    println!("{:?}", a);
    // if mutex from std::sync a => Mutex { data: 11, poisoned: false, .. }
    // if mutex from tokio a => Mutex { data: 11 }



    // println!("{:?}", a_clone); // fails: a_clone was moved into the spawned task (and dropped when it finished).
}
