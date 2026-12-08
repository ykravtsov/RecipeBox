use std::collections::HashMap;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use sea_orm::DatabaseConnection;
use uuid::Uuid;

use crate::services::auth::Claims;
use crate::error::AppError;
use crate::services::recipes as recipe_service;
use crate::views::recipe::{CreateRecipe, RecipeResponse};

pub async fn get_recipes(
    claims: Claims,
    State(db): State<DatabaseConnection>,
) -> Result<Json<Vec<RecipeResponse>>, AppError> {
    Ok(Json(recipe_service::list(&db, &claims).await?))
}

pub async fn get_recipe(
    claims: Claims,
    State(db): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
) -> Result<Json<RecipeResponse>, AppError> {
    Ok(Json(recipe_service::get(&db, &claims, id).await?))
}

pub async fn create_recipe(
    claims: Claims,
    State(db): State<DatabaseConnection>,
    Json(payload): Json<CreateRecipe>,
) -> Result<Json<RecipeResponse>, AppError> {
    Ok(Json(recipe_service::create(&db, &claims, payload).await?))
}

pub async fn update_recipe(
    claims: Claims,
    State(db): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
    Json(payload): Json<CreateRecipe>,
) -> Result<Json<RecipeResponse>, AppError> {
    Ok(Json(recipe_service::update(&db, &claims, id, payload).await?))
}

pub async fn search_recipes(
    claims: Claims,
    State(db): State<DatabaseConnection>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Vec<RecipeResponse>>, AppError> {
    Ok(Json(recipe_service::search(&db, &claims, &params).await?))
}

pub async fn delete_recipe(
    claims: Claims,
    State(db): State<DatabaseConnection>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    recipe_service::delete(&db, &claims, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
