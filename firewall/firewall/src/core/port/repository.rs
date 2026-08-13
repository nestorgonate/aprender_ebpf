use crate::core::domain::entity::firewall::ControlIP;

#[async_trait::async_trait]
pub trait FirewallRepository {
    async fn list_ip_addresses(&self) -> Result<Vec<ControlIP>, Box<dyn std::error::Error>>;
    async fn add_ip_address(&self, control_ip: ControlIP) -> Result<(), Box<dyn std::error::Error>>;
}