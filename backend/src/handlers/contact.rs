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
    models::contact::{AddContactRequest, Contact, UpdateContactRequest},
    state::AppState,
};

pub async fn add(
    State(state): State<AppState>,
    CurrentUser(current_user): CurrentUser,
    Json(request): Json<AddContactRequest>,
) -> Result<impl IntoResponse, AppError> {
    let new_contact = Contact::add(current_user, request, &state.pool).await?;

    Ok((StatusCode::CREATED, Json(new_contact)))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(contact_id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    Contact::delete(current_user, contact_id, &state.pool).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn update_name(
    State(state): State<AppState>,
    Path(contact_id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
    Json(request): Json<UpdateContactRequest>,
) -> Result<impl IntoResponse, AppError> {
    let updated_contact =
        Contact::update_name(current_user, contact_id, request, &state.pool).await?;

    Ok((StatusCode::OK, Json(updated_contact.saved_name)))
}

pub async fn fetch_all_contacts(
    State(state): State<AppState>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    let contacts = Contact::fetch_all_contacts(current_user, &state.pool).await?;

    Ok((StatusCode::OK, Json(contacts)))
}

pub async fn get_profile(
    State(state): State<AppState>,
    Path(contact_id): Path<Uuid>,
    CurrentUser(current_user): CurrentUser,
) -> Result<impl IntoResponse, AppError> {
    let contact = Contact::get_profile(current_user, contact_id, &state.pool)
        .await?
        .ok_or(AppError::UserNotFound)?;

    Ok((StatusCode::OK, Json(contact)))
}
