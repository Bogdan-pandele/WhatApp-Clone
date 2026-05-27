use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::{
    app_error::AppError,
    auth::CurrentUser,
    models::message::{EditMessageRequest, Message, SendMessageRequest},
    state::AppState,
};

#[derive(Serialize, Deserialize)]
pub struct PaginationParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

pub async fn send(
    State(state): State<AppState>,
    CurrentUser(current_user): CurrentUser,
    Json(mut request): Json<SendMessageRequest>,
) -> Result<impl IntoResponse, AppError> {
    request.sender_id = current_user;

    request
        .validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    let message = Message::send(request, &state.pool).await?;

    Ok((StatusCode::CREATED, Json(message)))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    Message::delete(id, current_user, &state.pool).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn edit(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
    Json(request): Json<EditMessageRequest>,
) -> Result<impl IntoResponse, AppError> {
    let edited = Message::edit(id, current_user, request, &state.pool).await?;

    Ok((StatusCode::OK, Json(edited)))
}

pub async fn find_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    let message = Message::find_by_id(id, current_user, &state.pool).await?;

    Ok((StatusCode::OK, Json(message)))
}

pub async fn fetch_for_chat(
    State(state): State<AppState>,
    Path(chat_id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
    Query(params): Query<PaginationParams>,
) -> Result<impl IntoResponse, AppError> {
    let page = params.page.unwrap_or(1);
    let limit = params.limit.unwrap_or(50);

    let messages = Message::fetch_for_chat(chat_id, current_user, page, limit, &state.pool).await?;

    Ok((StatusCode::OK, Json(messages)))
}
