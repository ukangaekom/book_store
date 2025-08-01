use std::error::Error;
use sqlx::Row;


#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {

    // Url for connecting to postsgress database
    let url= "postgres://dbuser:mysecretpassword@localhost:5432/bookstore";

    // let mut conn = sqlx::postgres::PgConnection::connect(url).await?; //Don't use this in production
    let pool = sqlx::postgres::PgPool::connect(url).await?; // Use this in production

    let res = sqlx::query("Select 1 + 1 as sum")
        .fetch_one(&pool).await?;

    let sum: i32 = res.get("sum");
    println!("1 + 1 = {sum}");

    Ok(())
}
