use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::models::status::Status;

pub struct MessageReceipt {
    pub message_id: Uuid,
    pub user_id: Uuid,
    pub status: Status,
    pub updated_at: DateTime<Utc>,
}
