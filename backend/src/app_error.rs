use axum::{Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    DatabaseError(sqlx::Error),
    UserNotFound,
    UserAlreadyExists,
    MessageNotFound,
    Unauthorized,
    MissingGroupName,
    CodeExpired,
    InvalidCode,
    ChatNotFound,
    ValidationError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        eprintln!("Error {:?}", self);
        let (status, error_message) = match self {
            AppError::DatabaseError(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error".to_string(),
            ),

            AppError::UserNotFound => (StatusCode::NOT_FOUND, "User not found".to_string()),

            AppError::ChatNotFound => (StatusCode::NOT_FOUND, "Chat not found".to_string()),

            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized access".to_string()),

            AppError::MissingGroupName => (
                StatusCode::BAD_REQUEST,
                "A group chat must have a name!".to_string(),
            ),

            AppError::MessageNotFound => {
                (StatusCode::NOT_FOUND, "Message was not found".to_string())
            }

            AppError::UserAlreadyExists => (
                StatusCode::CONFLICT,
                "Phone number already exists".to_string(),
            ),

            AppError::ValidationError(msg) => (StatusCode::UNPROCESSABLE_ENTITY, msg),

            AppError::CodeExpired => (
                StatusCode::UNAUTHORIZED,
                "Invalid or expired code".to_string(),
            ),

            AppError::InvalidCode => (
                StatusCode::UNAUTHORIZED,
                "Invalid or expired code".to_string(),
            ),
        };

        let body = Json(json!({"error": error_message}));

        (status, body).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(value: sqlx::Error) -> Self {
        AppError::DatabaseError(value)
    }
}
