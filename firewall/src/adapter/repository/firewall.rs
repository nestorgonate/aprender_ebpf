use std::error::Error;
use async_trait::async_trait;
use crate::core::domain::entity::firewall::ControlIP;
use sqlx::{PgPool, Row};
use crate::core::port::repository::FirewallRepository;

pub struct FirewallRepo{
    db_conn: PgPool
}

impl FirewallRepo {
    pub fn new(db_conn: PgPool) -> FirewallRepo {
        FirewallRepo {
            db_conn
        }
    }
}

#[async_trait]
impl FirewallRepository for FirewallRepo {
    async fn list_ip_addresses(&self) -> Result<Vec<ControlIP>, Box<dyn Error>> {
        let rows = sqlx::query(
            "select id, ip_address, control, created_at from control_ip").fetch_all(&self.db_conn).await?;
        let control_ip: Vec<ControlIP> = rows.into_iter().map(|row|ControlIP{
            id: row.get("id"),
            ip_address: row.get("ip_address"),
            control: row.get("control"),
            created_at: row.get("created_at"),
        }).collect();
        Ok(control_ip)
    }

    async fn add_ip_address(&self, control_ip: ControlIP) -> Result<(), Box<dyn Error>> {
        let query = "INSERT INTO control_ip (ip_address, control, created_at) VALUES ($1, $2, $3) ON CONFLICT (ip_address) DO UPDATE SET control = EXCUDED.control";
        sqlx::query(query)
            .bind(control_ip.ip_address)
            .bind(control_ip.control)
            .bind(control_ip.created_at)
            .execute(&self.db_conn).await?;
        Ok(())
    }
}