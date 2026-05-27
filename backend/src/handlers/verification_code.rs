use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use jsonwebtoken::{DecodingKey, Validation, decode};
use serde_json::json;
use validator::Validate;

use crate::{
    app_error::AppError,
    auth::{RefreshRequest, generate_jwt, refresh_jwt},
    models::{
        user::User,
        verification_code::{CreateCodeRequest, VerificationCode, VerifyCodeRequest},
    },
    state::AppState,
};

pub async fn create(
    State(state): State<AppState>,
    Json(request): Json<CreateCodeRequest>,
) -> Result<impl IntoResponse, AppError> {
    request
        .validate()
        .map_err(|_| AppError::ValidationError("Invalid phone number".to_string()))?;

    VerificationCode::create(request, &state.pool).await?;

    Ok(StatusCode::OK)
}

pub async fn verify(
    State(state): State<AppState>,
    Json(request): Json<VerifyCodeRequest>,
) -> Result<impl IntoResponse, AppError> {
    request
        .validate()
        .map_err(|_| AppError::ValidationError("Invalid phone number".to_string()))?;

    VerificationCode::verify(&request, &state.pool).await?;

    let result = User::find_or_create(request.phone_number, &state.pool).await?;

    let (access_token, refresh_token) = generate_jwt(result.user.id, state)?;

    Ok((
        StatusCode::OK,
        Json(
            json!({"access_token": access_token, "refresh_token": refresh_token, "is_new": result.is_new}),
        ),
    ))
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(request): Json<RefreshRequest>,
) -> Result<impl IntoResponse, AppError> {
    let access_token = refresh_jwt(state, request.refresh_token)?;

    Ok((StatusCode::OK, Json(json!({"token": access_token}))))
}
