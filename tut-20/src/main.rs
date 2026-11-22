use tokio_util::task::TaskTracker;


#[tokio::main]
async fn main() {
    let task_tracker = TaskTracker::new();

    for i in 0..5 {
        task_tracker.spawn(async move {
            println!("Task: {}", i);
        });
    }

    task_tracker.close();
    task_tracker.wait().await;

    println!("All tasks are finished");
}
