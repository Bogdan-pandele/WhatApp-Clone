use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, query_scalar};
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::{app_error::AppError, models::role::Role};

fn validate_chat(request: &CreateChatRequest) -> Result<(), ValidationError> {
    if request.is_group && request.group_name.is_none() {
        return Err(ValidationError::new("Group chat must have a name"));
    }

    if !request.is_group && request.group_name.is_some() {
        return Err(ValidationError::new("Chat's cannot have a name"));
    }

    Ok(())
}

#[derive(Validate, Serialize, Deserialize)]
#[validate(schema(function = "validate_chat"))]
pub struct CreateChatRequest {
    pub is_group: bool,
    pub group_name: Option<String>,
    pub participants: Vec<Uuid>,
}

#[derive(Validate, Serialize, Deserialize)]
pub struct UpdateGroupRequest {
    #[validate(length(min = 1))]
    pub new_name: String,
}

#[derive(Serialize, Deserialize)]
pub struct Chat {
    pub id: Uuid,
    pub is_group: bool,
    pub group_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl Chat {
    pub async fn create(
        request: CreateChatRequest,
        transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    ) -> Result<Self, AppError> {
        let new_id = Uuid::new_v4();
        sqlx::query_as!(
            Self,
            r#"INSERT INTO chats (id, is_group, group_name) 
            VALUES ($1, $2, $3) 
            RETURNING id, is_group, group_name, created_at"#,
            new_id,
            request.is_group,
            request.group_name
        )
        .fetch_one(&mut **transaction)
        .await
        .map_err(AppError::from)
    }

    pub async fn update_group_name(
        id: Uuid,
        request: UpdateGroupRequest,
        admin_id: Uuid,
        pool: &PgPool,
    ) -> Result<String, AppError> {
        let role = query_scalar!(
            r#"SELECT role as "role: Role" from chat_members WHERE chat_id = $1 AND user_id = $2"#,
            id,
            admin_id
        )
        .fetch_optional(pool)
        .await?
        .ok_or(AppError::UserNotFound)?;

        if role != Role::Admin {
            return Err(AppError::Unauthorized);
        }

        let updated_name = sqlx::query_scalar!(
            r#"UPDATE chats SET group_name = $1 
        WHERE id = $2 AND is_group = true
        RETURNING group_name"#,
            request.new_name,
            id
        )
        .fetch_one(pool)
        .await
        .map_err(AppError::from)?;

        updated_name.ok_or(AppError::ValidationError("Invalid name".to_string()))
    }

    pub async fn find_by_id(chat_id: Uuid, user_id: Uuid, pool: &PgPool) -> Result<Self, AppError> {
        let is_member = sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM chat_members WHERE chat_id = $1 AND user_id = $2) as "exists!""#,
            chat_id,
            user_id
        ).fetch_one(pool).await.map_err(AppError::from)?;

        if !is_member {
            return Err(AppError::ChatNotFound);
        }

        let chat = sqlx::query_as!(Self, r#"SELECT * FROM chats WHERE id = $1"#, chat_id)
            .fetch_optional(pool)
            .await?
            .ok_or(AppError::ChatNotFound)?;

        Ok(chat)
    }
}
