use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::app_error::AppError;

#[derive(Serialize, Deserialize)]
pub struct AddContactRequest {
    pub contact_id: Uuid,
    pub saved_name: String,
}

#[derive(Serialize, Deserialize)]
pub struct UpdateContactRequest {
    pub new_name: String,
}

#[derive(Serialize)]
pub struct ContactProfile {
    pub contact_id: Uuid,
    pub saved_name: String,
    pub phone_number: String,
    pub profile_picture: Option<String>,
    pub last_seen: DateTime<Utc>,
}
pub struct Contact {
    pub user_id: Uuid,
    pub contact_id: Uuid,
    pub saved_name: String,
}

impl Contact {
    pub async fn add(
        user_id: Uuid,
        request: AddContactRequest,
        pool: &PgPool,
    ) -> Result<ContactProfile, AppError> {
        let user_exists = sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM users WHERE id = $1) as "exists!""#,
            request.contact_id
        )
        .fetch_one(pool)
        .await?;

        if !user_exists {
            return Err(AppError::UserNotFound);
        }

        sqlx::query!(
            r#"INSERT INTO contacts (user_id, contact_id, saved_name) 
            VALUES ($1, $2, $3) 
            ON CONFLICT(user_id, contact_id) 
            DO UPDATE SET saved_name = $3
            "#,
            user_id,
            request.contact_id,
            request.saved_name,
        )
        .execute(pool)
        .await
        .map_err(AppError::from)?;

        sqlx::query_as!(
            ContactProfile,
            r#"
        SELECT c.contact_id, c.saved_name, u.phone_number, u.profile_picture, u.last_seen
        FROM contacts c JOIN users u ON u.id = c.contact_id
        WHERE c.user_id = $1 AND c.contact_id = $2"#,
            user_id,
            request.contact_id
        )
        .fetch_one(pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn delete(user_id: Uuid, contact_id: Uuid, pool: &PgPool) -> Result<(), AppError> {
        let result = sqlx::query!(
            "DELETE FROM contacts WHERE user_id = $1 AND contact_id = $2",
            user_id,
            contact_id
        )
        .execute(pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::UserNotFound);
        }

        Ok(())
    }

    pub async fn update_name(
        user_id: Uuid,
        contact_id: Uuid,
        request: UpdateContactRequest,
        pool: &PgPool,
    ) -> Result<Self, AppError> {
        sqlx::query_as!(
            Self,
            r#"UPDATE contacts SET saved_name = $3 WHERE user_id = $1 and contact_id = $2 
            RETURNING user_id, contact_id, saved_name"#,
            user_id,
            contact_id,
            request.new_name
        )
        .fetch_one(pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn fetch_all_contacts(
        user_id: Uuid,
        pool: &PgPool,
    ) -> Result<Vec<ContactProfile>, sqlx::error::Error> {
        sqlx::query_as!(
            ContactProfile,
            r#"SELECT c.contact_id, c.saved_name, u.phone_number, u.profile_picture, u.last_seen 
            FROM contacts c JOIN users u ON c.contact_id = u.id 
            WHERE c.user_id = $1 ORDER BY c.saved_name ASC"#,
            user_id
        )
        .fetch_all(pool)
        .await
    }

    pub async fn get_profile(
        user_id: Uuid,
        contact_id: Uuid,
        pool: &PgPool,
    ) -> Result<Option<ContactProfile>, AppError> {
        sqlx::query_as!(
            ContactProfile,
            r#"SELECT c.contact_id, c.saved_name, u.phone_number, u.profile_picture, u.last_seen 
            FROM contacts c JOIN users u ON u.id = c.contact_id
            WHERE c.user_id = $1 AND c.contact_id = $2"#,
            user_id,
            contact_id
        )
        .fetch_optional(pool)
        .await
        .map_err(AppError::from)
    }
}
