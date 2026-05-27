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
    models::chat_member::{AddMemberRequest, ChatMember},
    state::AppState,
};

pub async fn add(
    State(state): State<AppState>,
    CurrentUser(current_user): CurrentUser,
    Json(request): Json<AddMemberRequest>,
) -> Result<impl IntoResponse, AppError> {
    let mut conn = state.pool.acquire().await?;
    ChatMember::add(request, current_user, &mut conn).await?;

    Ok(StatusCode::OK)
}

pub async fn exit_group(
    State(state): State<AppState>,
    Path(chat_id): Path<uuid::Uuid>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    ChatMember::exit_group(chat_id, current_user, &state.pool).await?;

    Ok(StatusCode::OK)
}

pub async fn remove_from_group(
    State(state): State<AppState>,
    Path((chat_id, target_id)): Path<(Uuid, Uuid)>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    ChatMember::remove_from_group(chat_id, target_id, current_user, &state.pool).await?;
    Ok(())
}

pub async fn fetch_participants(
    State(state): State<AppState>,
    Path(chat_id): Path<uuid::Uuid>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    let participants = ChatMember::fetch_participants(chat_id, current_user, &state.pool).await?;

    Ok((StatusCode::OK, Json(participants)))
}

pub async fn fetch_user_inbox(
    State(state): State<AppState>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    let inbox = ChatMember::fetch_user_inbox(current_user, &state.pool).await?;

    Ok((StatusCode::OK, Json(inbox)))
}
