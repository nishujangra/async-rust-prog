use std::thread;
use std::thread::sleep;

use std::{future::Future, time::{Instant, Duration}};


#[tokio::main]
async fn main() {
    let when = Instant::now() + Duration::from_secs(2);

    let delay = Delay {when};
    delay.await;


    println!("Hello world");
}


struct Delay {
    when: Instant,
}


impl Future for Delay {
    type Output = ();

    fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<Self::Output> {
        if self.when < Instant::now() {
            std::task::Poll::Ready(())
        }
        else {
            let waker = cx.waker().clone();
            let when = self.when;

            thread::spawn(move || {
                sleep(when - Instant::now());
                waker.wake()
            });

            std::task::Poll::Pending
        }
    }
}