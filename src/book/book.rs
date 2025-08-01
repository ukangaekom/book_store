// Structs
pub struct Book{
    pub title: String,
    pub author: String,
    pub isbn: String,
}

// Create Book Function

async fn create(book: &Book, pool: &sqlx::Pool) -> Result<(), Box<dyn Error>>{

    let query =  "INSERT INTO book (title, author, isbn) VALUES ($1, $2, $3)";



    sqlx::query(query)
        .bind(&book.title)
        .bind(&book.author)
        .bind(&book.isbn)
        .execute(pool)
        .await?;

        Ok(())
}



// Update Book

async fn update(
    book: &Book, isbn: &str, pool: &sqlx:PgPool
    ) -> Result<(), Box<dyn Error>>{

        let query = "UPDATE book SET title = $1, author = $2 where isbn = $3"; 
    

    sqlx::query(query)
        .bind(&book.title)
        .bind(&book.author)
        .bind(&book.isbn)
        .execute(pool)
        .await?;


    Ok(())

}


// Read Book

async fn read(pool: &sqlx::PgPool) -> Result<Book, Box<dyn Error>>{

    let q = "SELECT title, author, isbn FROM book";
    let query = sqlx::query(q);


    let row = query.fetch_one(conn).await?


    let book = Book{
        title: row.get("title"),
        author: row.get("author")
    }
}

