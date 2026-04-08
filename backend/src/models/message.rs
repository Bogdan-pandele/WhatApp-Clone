use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::models::message_type::MessageType;

pub struct Message {
    pub id: Uuid,
    pub chat_id: Uuid,
    pub sender_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub content: String,
    pub message_type: MessageType,
}
