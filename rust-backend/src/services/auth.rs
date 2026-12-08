use bcrypt::{hash, verify, DEFAULT_COST};
use jsonwebtoken::{encode, EncodingKey, Header};
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AuthError};
use crate::models::user::{ActiveModel, Column, Entity};
use crate::views::auth::{AuthResponse, LoginRequest, RegisterRequest};

pub async fn seed_test_user(db: &DatabaseConnection) -> Result<(), AppError> {
    let existing = Entity::find()
        .filter(Column::Email.eq("testuser@example.com"))
        .one(db)
        .await?;
    if existing.is_none() {
        let password_hash = hash("Test123!", DEFAULT_COST)?;
        let user = ActiveModel {
            id: Set(Uuid::new_v4()),
            email: Set("testuser@example.com".to_string()),
            password_hash: Set(password_hash),
            created_at: Set(chrono::Utc::now()),
        };
        user.insert(db).await?;
    }
    Ok(())
}

pub async fn register(db: &DatabaseConnection, req: RegisterRequest) -> Result<AuthResponse, AppError> {
    let existing = Entity::find()
        .filter(Column::Email.eq(&req.email))
        .one(db)
        .await?;
    if existing.is_some() {
        return Err(AppError::Conflict("User already exists".into()));
    }
    if req.email.trim().is_empty() || !req.email.contains('@') {
        return Err(AppError::BadRequest("Valid email is required".into()));
    }
    if req.password.len() < 6 {
        return Err(AppError::BadRequest("Password must be at least 6 characters".into()));
    }

    let password_hash = hash(req.password, DEFAULT_COST)?;
    let user = ActiveModel {
        id: Set(Uuid::new_v4()),
        email: Set(req.email),
        password_hash: Set(password_hash),
        created_at: Set(chrono::Utc::now()),
    };
    let user = user.insert(db).await?;
    let token = issue_token(&user.id.to_string())?;
    Ok(AuthResponse { token })
}

pub async fn login(db: &DatabaseConnection, req: LoginRequest) -> Result<AuthResponse, AppError> {
    let user = Entity::find()
        .filter(Column::Email.eq(&req.email))
        .one(db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid credentials".into()))?;

    if !verify(&req.password, &user.password_hash)? {
        return Err(AppError::Unauthorized("Invalid credentials".into()));
    }

    let token = issue_token(&user.id.to_string())?;
    Ok(AuthResponse { token })
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
}

pub fn issue_token(user_id: &str) -> Result<String, AuthError> {
    let jwt_secret = std::env::var("JWT_SECRET").map_err(|_| AuthError::InvalidToken)?;
    let jwt_expiration_days: i64 = std::env::var("JWT_EXPIRATION_DAYS")
        .unwrap_or_else(|_| "7".to_string())
        .parse()
        .unwrap_or(7);

    let expiration = chrono::Utc::now()
        .checked_add_signed(chrono::Duration::days(jwt_expiration_days))
        .ok_or(AuthError::InvalidToken)?
        .timestamp() as usize;

    encode(
        &Header::default(),
        &Claims {
            sub: user_id.to_owned(),
            exp: expiration,
        },
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    )
    .map_err(|_| AuthError::InvalidToken)
}
