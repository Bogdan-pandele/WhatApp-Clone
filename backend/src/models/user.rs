use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use crate::app_error::AppError;

#[derive(Validate, Deserialize)]
pub struct CreateUserRequest {
    #[validate(length(
        min = 2,
        max = 50,
        message = "Name must be between 2 and 50 characters"
    ))]
    pub name: String,

    pub phone_number: String,
}

pub struct ReturnFindOrCreate {
    pub user: User,
    pub is_new: bool,
}

#[derive(Validate, Deserialize)]
pub struct UpdateUserRequest {
    #[validate(length(
        min = 2,
        max = 50,
        message = "Name must be between 2 and 50 characters"
    ))]
    pub name: Option<String>,
    pub profile_picture: Option<String>,
}

#[derive(Serialize)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub phone_number: String,
    pub profile_picture: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
}

impl User {
    pub async fn find_by_id(id: Uuid, pool: &PgPool) -> Result<Option<Self>, AppError> {
        sqlx::query_as!(Self, "SELECT * FROM users WHERE id=$1", id)
            .fetch_optional(pool)
            .await
            .map_err(AppError::from)
    }

    pub async fn delete_user(id: Uuid, pool: &PgPool) -> Result<(), AppError> {
        sqlx::query!("DELETE FROM users WHERE id=$1", id)
            .execute(pool)
            .await?;

        Ok(())
    }

    pub async fn find_by_phone(
        phone_number: &str,
        pool: &PgPool,
    ) -> Result<Option<Self>, AppError> {
        sqlx::query_as!(
            Self,
            "SELECT * FROM users WHERE phone_number=$1",
            phone_number
        )
        .fetch_optional(pool)
        .await
        .map_err(AppError::from)
    }

    // #[debug_handler]
    pub async fn find_or_create(
        phone_number: String,
        pool: &PgPool,
    ) -> Result<ReturnFindOrCreate, AppError> {
        let existing = sqlx::query_as!(
            Self,
            "SELECT * from users WHERE phone_number = $1",
            phone_number
        )
        .fetch_optional(pool)
        .await?;

        if let Some(exists) = existing {
            return Ok(ReturnFindOrCreate {
                user: exists,
                is_new: false,
            });
        }

        let new_id = Uuid::new_v4();

        let new_user= sqlx::query_as!(
            Self,
            "INSERT INTO users (id, name, phone_number) VALUES ($1, $2, $3) RETURNING id, name, phone_number, profile_picture, created_at, last_seen",
            new_id,
            phone_number,
            phone_number
        ).fetch_one(pool).await.map_err(AppError::from)?;

        Ok(ReturnFindOrCreate {
            user: new_user,
            is_new: true,
        })
    }

    pub async fn update_profile(
        id: Uuid,
        user: UpdateUserRequest,
        pool: &PgPool,
    ) -> Result<Self, AppError> {
        sqlx::query_as!(
            Self,
            r#"UPDATE users SET name = COALESCE($1, name), profile_picture = COALESCE($2, profile_picture) 
            WHERE id = $3 
            RETURNING id, name, profile_picture, phone_number, created_at, last_seen"#,
            user.name,
            user.profile_picture,
            id
        ).fetch_one(pool).await.map_err(AppError::from)
    }

    pub async fn update_last_seen(id: Uuid, pool: &PgPool) -> Result<(), AppError> {
        sqlx::query!(
            "UPDATE users SET last_seen = CURRENT_TIMESTAMP WHERE id = $1",
            id
        )
        .execute(pool)
        .await?;
        Ok(())
    }
}
