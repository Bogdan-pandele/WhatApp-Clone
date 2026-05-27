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
    models::{
        chat::{Chat, CreateChatRequest, UpdateGroupRequest},
        chat_member::{AddMemberRequest, ChatMember},
        role::Role,
    },
    state::AppState,
};
pub async fn create(
    State(state): State<AppState>,
    CurrentUser(admin): CurrentUser,
    Json(request): Json<CreateChatRequest>,
) -> Result<impl IntoResponse, AppError> {
    request
        .validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    let mut tx = state.pool.begin().await?;

    let participants = request.participants.clone();
    let new_chat = Chat::create(request, &mut tx).await?;

    ChatMember::add_initial(
        AddMemberRequest {
            chat_id: new_chat.id,
            user_id: admin,
            role: Role::Admin,
        },
        &mut *tx,
    )
    .await?;

    for p in participants {
        if p == admin {
            continue;
        }

        ChatMember::add_initial(
            AddMemberRequest {
                chat_id: new_chat.id,
                user_id: p,
                role: Role::User,
            },
            &mut tx,
        )
        .await?;
    }

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(new_chat)))
}

pub async fn update_group_name(
    State(state): State<AppState>,
    Path(chat_id): Path<Uuid>,
    CurrentUser(admin): CurrentUser,
    Json(request): Json<UpdateGroupRequest>,
) -> Result<impl IntoResponse, AppError> {
    let new_name = Chat::update_group_name(chat_id, request, admin, &state.pool).await?;

    Ok((StatusCode::OK, Json(new_name)))
}

pub async fn find_by_id(
    State(state): State<AppState>,
    Path(chat_id): Path<Uuid>,
    CurrentUser(user_id): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    let chat = Chat::find_by_id(chat_id, user_id, &state.pool).await?;

    Ok((StatusCode::OK, Json(chat)))
}
