use rust_backend::{build_router, connect_and_migrate, seed_test_user};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db = connect_and_migrate(&database_url).await?;

    let seed_test_user_enabled = std::env::var("SEED_TEST_USER")
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    if seed_test_user_enabled {
        seed_test_user(&db).await?;
    }

    let app = build_router(db);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
