//! Database connection and pool management

use sqlx::{PgPool, Pool, Postgres};
use anyhow::Result;

pub type DbPool = Pool<Postgres>;

pub async fn establish_connection(database_url: &str) -> Result<DbPool> {
    let pool = PgPool::connect(database_url).await?;
    
    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;
    
    tracing::info!("✅ Connected to database successfully");
    Ok(pool)
}

pub async fn check_database_health(pool: &DbPool) -> Result<()> {
    sqlx::query("SELECT 1")
        .execute(pool)
        .await?;
    Ok(())
}
