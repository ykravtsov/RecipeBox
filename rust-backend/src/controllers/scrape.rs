use axum::Json;

use crate::services::auth::Claims;
use crate::error::AppError;
use crate::services::scrape as scrape_service;
use crate::views::scrape::{PhotoImportRequest, ScrapedRecipeResponse, ScrapeRequest};

pub async fn scrape_recipe(
    _claims: Claims,
    Json(req): Json<ScrapeRequest>,
) -> Result<Json<ScrapedRecipeResponse>, AppError> {
    Ok(Json(scrape_service::scrape(&req.url).await?))
}

pub async fn import_recipe_photo(
    _claims: Claims,
    Json(req): Json<PhotoImportRequest>,
) -> Result<Json<ScrapedRecipeResponse>, AppError> {
    let mime = req.mime_type.as_deref().unwrap_or("image/jpeg");
    Ok(Json(scrape_service::scrape_photo(&req.image_base64, mime).await?))
}
