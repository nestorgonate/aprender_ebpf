use serde::Serialize;

#[derive(Serialize)]
pub struct NetworkDTO{
    pub ip_address: String,
    pub control: bool
}