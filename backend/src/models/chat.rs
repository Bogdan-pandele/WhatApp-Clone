use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct Chat {
    pub id: Uuid,
    pub is_group: bool,
    pub group_name: Option<String>,
    pub created_at: DateTime<Utc>,
}
