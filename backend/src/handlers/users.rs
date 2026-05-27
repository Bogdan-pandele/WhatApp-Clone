use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    app_error::AppError,
    auth::CurrentUser,
    models::user::{UpdateUserRequest, User},
    state::AppState,
};

pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    if current_user != id {
        return Err(AppError::Unauthorized);
    }
    User::delete_user(id, &state.pool).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn find_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    CurrentUser(_): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    let user = User::find_by_id(id, &state.pool).await?;

    match user {
        Some(u) => Ok((StatusCode::OK, Json(u))),
        None => Err(AppError::UserNotFound),
    }
}

pub async fn find_by_phone(
    State(state): State<AppState>,
    Path(phone_number): Path<String>,
    CurrentUser(_): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    let user = User::find_by_phone(&phone_number, &state.pool).await?;

    match user {
        Some(u) => Ok((StatusCode::OK, Json(u))),
        None => Err(AppError::UserNotFound),
    }
}

pub async fn update_profile(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
    Json(request): Json<UpdateUserRequest>,
) -> Result<impl IntoResponse, AppError> {
    if current_user != id {
        return Err(AppError::Unauthorized);
    }

    request
        .validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    let updated_user = User::update_profile(id, request, &state.pool).await?;

    Ok((StatusCode::OK, Json(updated_user)))
}
