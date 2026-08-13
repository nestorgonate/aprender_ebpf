pub struct ControlIP{
    pub id: i64,
    pub ip_address: String,
    pub control: bool,
    pub created_at: chrono::NaiveDateTime,
}

impl ControlIP{
    pub fn new(ip_address: String, control: bool, created_at: chrono::NaiveDateTime) -> Self {
        ControlIP{
            id: 0,
            ip_address,
            control,
            created_at
        }
    }
}