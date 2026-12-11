//! Database connection pool and migration runner

use sqlx::{postgres::PgPoolOptions, PgPool, Row};
use tracing::{info, warn};
use anyhow::Result;

/// Database connection pool wrapper
#[derive(Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    /// Create new database connection pool
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(20)
            .acquire_timeout(std::time::Duration::from_secs(30))
            .idle_timeout(std::time::Duration::from_secs(600))
            .max_lifetime(std::time::Duration::from_secs(1800))
            .connect(database_url)
            .await?;

        info!("Database connection pool created");

        Ok(Self { pool })
    }

    /// Get the underlying pool
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Run database migrations
    pub async fn migrate(&self) -> Result<()> {
        info!("Running database migrations...");
        sqlx::migrate!("./migrations").run(&self.pool).await?;
        info!("Migrations completed");
        Ok(())
    }

    /// Check database connectivity
    pub async fn health_check(&self) -> Result<()> {
        sqlx::query("SELECT 1").fetch_one(&self.pool).await?;
        Ok(())
    }

    /// Get database statistics
    pub async fn stats(&self) -> Result<DatabaseStats> {
        let row = sqlx::query(
            r#"
            SELECT
                (SELECT count(*) FROM pg_stat_activity WHERE datname = current_database()) as active_connections,
                (SELECT setting::int FROM pg_settings WHERE name = 'max_connections') as max_connections,
                pg_database_size(current_database()) as database_size_bytes
            "#
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(DatabaseStats {
            active_connections: row.get("active_connections"),
            max_connections: row.get("max_connections"),
            database_size_bytes: row.get("database_size_bytes"),
        })
    }
}

/// Database statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct DatabaseStats {
    pub active_connections: i64,
    pub max_connections: i64,
    pub database_size_bytes: i64,
}

/// Initialize database for testing
#[cfg(test)]
pub async fn init_test_db() -> Result<Database> {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost:5432/sl_store_own_test".to_string());

    let db = Database::new(&database_url).await?;
    db.migrate().await?;
    Ok(db)
}