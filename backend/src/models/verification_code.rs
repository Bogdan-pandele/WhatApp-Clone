use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use validator::Validate;

use crate::app_error::AppError;

#[derive(Validate, Deserialize, Serialize)]
pub struct CreateCodeRequest {
    #[validate(length(min = 8, max = 15, message = "Invalid phone number"))]
    pub phone_number: String,
}

pub struct VerificationCode {
    pub phone_number: String,
    pub code: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Validate)]
pub struct VerifyCodeRequest {
    #[validate(length(min = 8, max = 15, message = "Invalid phone number"))]
    pub phone_number: String,
    pub code: String,
}

impl VerificationCode {
    pub async fn create(request: CreateCodeRequest, pool: &PgPool) -> Result<(), AppError> {
        sqlx::query!(
            r#"
        INSERT INTO verification_codes (phone_number, code, expires_at) VALUES ($1, $2, NOW() + INTERVAL '10 minutes')
        ON CONFLICT (phone_number) 
        DO UPDATE SET code = $2, expires_at = NOW() + INTERVAL '10 minutes'"#,
            request.phone_number,
            "123456"
        ).execute(pool).await?;

        Ok(())
    }

    pub async fn verify(request: &VerifyCodeRequest, pool: &PgPool) -> Result<(), AppError> {
        let record = sqlx::query!(
            "SELECT code, expires_at FROM verification_codes WHERE phone_number = $1",
            request.phone_number
        )
        .fetch_optional(pool)
        .await?
        .ok_or(AppError::InvalidCode)?;

        if record.expires_at < Utc::now() {
            return Err(AppError::CodeExpired);
        }

        if record.code != request.code {
            return Err(AppError::InvalidCode);
        }

        sqlx::query!(
            "DELETE FROM verification_codes WHERE phone_number = $1",
            request.phone_number
        )
        .execute(pool)
        .await?;

        Ok(())
    }
}
