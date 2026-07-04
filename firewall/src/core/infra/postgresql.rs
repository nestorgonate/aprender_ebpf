use std::error::Error;
use log::info;
use sqlx::PgPool;

pub struct PostgresConnectionManager {
    database_url: String,
}

impl PostgresConnectionManager {
    pub fn new(database_url: String) -> PostgresConnectionManager {
        PostgresConnectionManager {
            database_url
        }
    }
    pub async fn new_postrgresql(&self) -> Result<PgPool, sqlx::Error> {
        let db_conn = PgPool::connect(&self.database_url).await?;
        Ok(db_conn)
    }

    pub async fn migrate(&self, db_conn: &PgPool) -> Result<(), Box<dyn Error>> {
        let query = "
        CREATE TABLE IF NOT EXISTS control_ip (
            id BIGSERIAL PRIMARY KEY,
            ip_address VARCHAR(45) NOT NULL UNIQUE,
            control BOOLEAN NOT NULL,
            created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
    ";
        sqlx::query(query).execute(db_conn).await?;
        info!("Base de datos actualizada");
        Ok(())
    }
}