use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use uuid::Uuid;

use crate::{
    app_error::AppError,
    auth::CurrentUser,
    models::{message_receipts::MessageReceipt, status::Status},
    state::AppState,
};

pub async fn mark_delivered(
    State(state): State<AppState>,
    Path(message_id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    MessageReceipt::upsert_status(message_id, current_user, Status::Delivered, &state.pool).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn mark_read(
    State(state): State<AppState>,
    Path(message_id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    MessageReceipt::upsert_status(message_id, current_user, Status::Read, &state.pool).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn mark_chat_as_read(
    State(state): State<AppState>,
    Path(chat_id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    MessageReceipt::mark_chat_as_read(chat_id, current_user, &state.pool).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn fetch_for_message(
    State(state): State<AppState>,
    Path(message_id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    let profiles = MessageReceipt::fetch_for_message(message_id, current_user, &state.pool).await?;

    Ok((StatusCode::OK, Json(profiles)))
}
