use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{app_error::AppError, models::status::Status};

#[derive(Serialize, Deserialize)]
pub struct ReceiptProfile {
    pub user_id: Uuid,
    pub name: String,
    pub profile_picture: Option<String>,
    pub status: Status,
    pub updated_at: DateTime<Utc>,
}
pub struct MessageReceipt {
    pub message_id: Uuid,
    pub user_id: Uuid,
    pub status: Status,
    pub updated_at: DateTime<Utc>,
}

impl MessageReceipt {
    pub async fn upsert_status(
        message_id: Uuid,
        user_id: Uuid,
        status: Status,
        pool: &PgPool,
    ) -> Result<(), AppError> {
        let message_exists = sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM messages WHERE id = $1) as "exists!""#,
            message_id
        )
        .fetch_one(pool)
        .await?;

        if !message_exists {
            return Err(AppError::MessageNotFound);
        }
        sqlx::query!(
            r#"
        INSERT INTO message_receipts (message_id, user_id, status, updated_at) VALUES ($1, $2, $3, NOW())
        ON CONFLICT (message_id, user_id)
        DO UPDATE SET
            status = $3,
            updated_at = NOW()
        WHERE message_receipts.status != 'read'"#,
            message_id,
            user_id,
            status as Status
        ).execute(pool).await?;

        Ok(())
    }

    pub async fn mark_chat_as_read(
        chat_id: Uuid,
        user_id: Uuid,
        pool: &PgPool,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
        INSERT INTO message_receipts (message_id, user_id, status, updated_at)
        SELECT m.id, $2, 'read', NOW()
        FROM messages m
        WHERE m.chat_id = $1 AND m.sender_id != $2
        ON CONFLICT (message_id, user_id)
        DO UPDATE SET 
        status = 'read', updated_at = NOW() WHERE message_receipts.status != 'read'"#,
            chat_id,
            user_id
        )
        .execute(pool)
        .await?;

        Ok(())
    }

    pub async fn fetch_for_message(
        message_id: Uuid,
        current_user: Uuid,
        pool: &PgPool,
    ) -> Result<Vec<ReceiptProfile>, AppError> {
        let is_sender = sqlx::query_scalar!(
            r#"
        SELECT EXISTS(SELECT 1 FROM messages WHERE id = $1 AND sender_id = $2) as "exists!""#,
            message_id,
            current_user
        )
        .fetch_one(pool)
        .await?;

        if !is_sender {
            return Err(AppError::Unauthorized);
        }

        sqlx::query_as!(
            ReceiptProfile,
            r#"
        SELECT u.id as user_id, u.name, u.profile_picture, mr.status as "status: Status", mr.updated_at
        FROM message_receipts mr
        JOIN users u ON u.id = mr.user_id
        WHERE mr.message_id = $1
        ORDER BY mr.updated_at DESC
        "#,
            message_id
        ).fetch_all(pool).await.map_err(AppError::from)
    }
}
