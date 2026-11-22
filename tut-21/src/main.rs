fn main() {
    println!("Hello, world!");
}


async fn add_one(x: i32) -> i32 {
    x+1
}

#[tokio::test]
async fn test_add_one() {
    let result = add_one(1).await;
    assert_eq!(result, 2);
}