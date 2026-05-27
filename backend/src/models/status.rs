use serde::{Deserialize, Serialize};

#[derive(sqlx::Type, Serialize, Deserialize)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum Status {
    Sent,
    Delivered,
    Read,
}
