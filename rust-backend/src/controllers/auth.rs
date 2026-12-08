use axum::{
    async_trait,
    extract::{FromRequestParts, State},
    http::request::Parts,
    Json,
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use sea_orm::DatabaseConnection;

use crate::error::{AppError, AuthError};
use crate::services::auth::{self as auth_service, Claims};
use crate::views::auth::{AuthResponse, LoginRequest, RegisterRequest};

#[async_trait]
impl<S> FromRequestParts<S> for Claims
where
    S: Send + Sync,
{
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get("authorization")
            .and_then(|header| header.to_str().ok())
            .and_then(|header| header.strip_prefix("Bearer "))
            .ok_or(AuthError::MissingToken)?;

        let jwt_secret = std::env::var("JWT_SECRET").map_err(|_| AuthError::InvalidToken)?;
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map(|token| token.claims)
        .map_err(|_| AuthError::InvalidToken)
    }
}

pub async fn register(
    State(db): State<DatabaseConnection>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    Ok(Json(auth_service::register(&db, req).await?))
}

pub async fn login(
    State(db): State<DatabaseConnection>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    Ok(Json(auth_service::login(&db, req).await?))
}
