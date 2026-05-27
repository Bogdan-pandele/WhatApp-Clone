use serde::{Deserialize, Serialize};

#[derive(sqlx::Type, PartialEq, Serialize, Deserialize)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
pub enum Role {
    User,
    Moderator,
    Admin,
}
