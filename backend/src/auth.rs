use axum::{extract::FromRequestParts, http::header};
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{app_error::AppError, state::AppState};

#[derive(Serialize, Deserialize)]
struct Claims {
    id: Uuid,
    exp: i64,
    token_type: String,
}

#[derive(Serialize, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

pub fn generate_jwt(user_id: Uuid, state: AppState) -> Result<(String, String), AppError> {
    let secret = state.jwt_secret;

    let access_token = encode(
        &Header::default(),
        &Claims {
            id: user_id,
            exp: (Utc::now() + Duration::minutes(30)).timestamp(),
            token_type: "access".to_string(),
        },
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| AppError::Unauthorized)?;

    let refresh_token = encode(
        &Header::default(),
        &Claims {
            id: user_id,
            exp: (Utc::now() + Duration::days(1)).timestamp(),
            token_type: "refresh".to_string(),
        },
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| AppError::Unauthorized)?;

    Ok((access_token, refresh_token))
}

pub fn refresh_jwt(state: AppState, refresh_token: String) -> Result<String, AppError> {
    let secret = &state.jwt_secret.as_bytes();
    let token_data = decode::<Claims>(
        refresh_token,
        &DecodingKey::from_secret(secret),
        &Validation::default(),
    )
    .map_err(|_| AppError::Unauthorized)?;
    if token_data.claims.token_type != "refresh" {
        return Err(AppError::Unauthorized);
    }

    let access_token = encode(
        &Header::default(),
        &Claims {
            id: token_data.claims.id,
            exp: (Utc::now() + Duration::minutes(30)).timestamp(),
            token_type: "access".to_string(),
        },
        &EncodingKey::from_secret(secret),
    )
    .map_err(|_| AppError::Unauthorized)?;

    Ok(access_token)
}

#[derive(Serialize, Deserialize)]
pub struct CurrentUser(pub Uuid);

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;
    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let secret = state.jwt_secret.clone();
        let access_token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .filter(|value| value.starts_with("Bearer "))
            .and_then(|str| str.split(" ").nth(1))
            .ok_or(AppError::Unauthorized)?;

        let token_data = decode::<Claims>(
            access_token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| AppError::Unauthorized)?;

        Ok(CurrentUser(token_data.claims.id))
    }
}
