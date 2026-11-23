use tokio::sync::OnceCell;



static DB: OnceCell<i32> = OnceCell::const_new();

async fn db() -> i32 {
    println!("init");
    10
}

async fn get_db() -> &'static i32 {
    println!("get");
    DB.get_or_init(db).await
}

#[tokio::main]
async fn main() {
    let a = get_db().await;
    let b = get_db().await;
    let c = get_db().await;

    println!("a: {}", a);
    println!("b: {}", b);
    println!("c: {}", c);
}
