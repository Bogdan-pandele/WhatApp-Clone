use serde::{Deserialize, Serialize};

#[derive(sqlx::Type, Debug, Serialize, Deserialize)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum MessageType {
    Text,
    Image,
    Video,
}
