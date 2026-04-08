use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::models::role::Role;

pub struct ChatMember {
    pub chat_id: Uuid,
    pub user_id: Uuid,
    pub role: Role,
    pub joined_at: DateTime<Utc>,
}
