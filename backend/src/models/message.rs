use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, query_as};
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::{app_error::AppError, models::message_type::MessageType};

fn validate_message(request: &SendMessageRequest) -> Result<(), ValidationError> {
    match request.message_type {
        MessageType::Text => {
            if request.content.trim().is_empty() {
                return Err(ValidationError::new("Text message cannot be empty"));
            }
        }

        MessageType::Image | MessageType::Video => {
            if request.media_url.is_none() {
                return Err(ValidationError::new("Media message requires an url"));
            }
        }
    }

    if request.content.trim().is_empty() && request.media_url.is_none() {
        return Err(ValidationError::new("Message cannot be empty"));
    }

    Ok(())
}

#[derive(Debug, Validate, Serialize, Deserialize)]
#[validate(schema(function = "validate_message"))]
pub struct SendMessageRequest {
    pub chat_id: Uuid,
    pub sender_id: Uuid,

    #[validate(length(max = 400, message = "Message cannot exceed 400 characters"))]
    pub content: String,
    #[validate(url(message = "Invalid media URL"))]
    pub media_url: Option<String>,
    pub message_type: MessageType,
}

#[derive(Serialize, Deserialize)]
pub struct EditMessageRequest {
    pub sender_id: Uuid,
    pub content: String,
}

#[derive(Serialize)]
pub struct Message {
    pub id: Uuid,
    pub chat_id: Uuid,
    pub sender_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub content: String,
    pub media_url: Option<String>,
    pub message_type: MessageType,
}

impl Message {
    pub async fn send(
        message_request: SendMessageRequest,
        pool: &PgPool,
    ) -> Result<Self, AppError> {
        let new_id = Uuid::new_v4();
        sqlx::query_as!(
            Self,
            r#"INSERT INTO messages (id, chat_id, sender_id, content, media_url, message_type) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id, chat_id, sender_id, content, media_url, message_type as "message_type: MessageType", created_at"#,
            new_id,
            message_request.chat_id,
            message_request.sender_id,
            message_request.content,
            message_request.media_url,
            message_request.message_type as MessageType
        ).fetch_one(pool).await.map_err(AppError::from)
    }

    pub async fn delete(id: Uuid, sender_id: Uuid, pool: &PgPool) -> Result<(), AppError> {
        sqlx::query!(
            "DELETE FROM messages WHERE id = $1 AND sender_id = $2",
            id,
            sender_id
        )
        .execute(pool)
        .await?;

        Ok(())
    }

    pub async fn edit(
        id: Uuid,
        sender_id: Uuid,
        request: EditMessageRequest,
        pool: &PgPool,
    ) -> Result<Self, AppError> {
        let existing = query_as!(
            Self,
            r#"SELECT id, chat_id, sender_id, created_at, content, media_url, message_type AS "message_type: MessageType" from messages WHERE id = $1 AND sender_id = $2"#,
            id,
            sender_id
        )
        .fetch_optional(pool)
        .await?.ok_or(AppError::MessageNotFound)?;

        match existing.message_type {
            MessageType::Image | MessageType::Video if existing.content.is_empty() => {
                return Err(AppError::ValidationError("Cannot edit message".to_string()));
            }

            MessageType::Image | MessageType::Video => {}

            MessageType::Text => {
                if request.content.trim().is_empty() {
                    return Err(AppError::ValidationError(
                        "Text message cannot have empty content".to_string(),
                    ));
                }
            }
        }

        sqlx::query_as!(
            Self,
            r#"UPDATE messages SET content = $1 WHERE id = $2 AND sender_id = $3 AND message_type IN ('text', 'image', 'video') RETURNING id, chat_id, sender_id, content, media_url, message_type as "message_type: MessageType", created_at"#,
            request.content,
            id,
            sender_id
        ).fetch_one(pool).await.map_err(AppError::from)
    }

    pub async fn find_by_id(id: Uuid, user_id: Uuid, pool: &PgPool) -> Result<Self, AppError> {
        sqlx::query_as!(Self, r#"SELECT m.id, m.chat_id, m.sender_id, m.content, m.media_url, m.message_type AS "message_type: MessageType", m.created_at 
        FROM messages m JOIN chat_members cm ON cm.chat_id = m.chat_id WHERE m.id = $1 AND cm.user_id = $2"#, id, user_id)
            .fetch_optional(pool)
            .await?.ok_or(AppError::MessageNotFound)
    }

    pub async fn fetch_for_chat(
        chat_id: Uuid,
        current_user: Uuid,
        page: i64,
        limit: i64,
        pool: &PgPool,
    ) -> Result<Vec<Self>, AppError> {
        let is_member = sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM chat_members WHERE chat_id = $1 AND user_id = $2) as "exists!""#,
            chat_id,
            current_user
        ).fetch_one(pool).await?;

        if !is_member {
            return Err(AppError::Unauthorized);
        }

        let offset = (page - 1) * limit;

        sqlx::query_as!(
            Self,
            r#"
        SELECT id, chat_id, sender_id, content, media_url, message_type as "message_type: MessageType", created_at
        FROM messages WHERE chat_id = $1 ORDER BY created_at DESC
        LIMIT $2 OFFSET $3"#,
            chat_id,
            limit,
            offset
        ).fetch_all(pool).await.map_err(AppError::from)
    }
}
