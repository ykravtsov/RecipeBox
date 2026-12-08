use crate::error::AppError;
use crate::views::scrape::{IngredientData, ScrapedRecipeResponse};

pub async fn scrape(url: &str) -> Result<ScrapedRecipeResponse, AppError> {
    Ok(to_response(crate::scrape::scrape_url(url).await?))
}

pub async fn scrape_photo(image_base64: &str, mime_type: &str) -> Result<ScrapedRecipeResponse, AppError> {
    if !mime_type.starts_with("image/") || mime_type.contains(';') || mime_type.contains('\n') {
        return Err(AppError::BadRequest("Unsupported image type".into()));
    }
    if image_base64.trim().is_empty() {
        return Err(AppError::BadRequest("Image is required".into()));
    }
    if image_base64.len() > 8_000_000 {
        return Err(AppError::BadRequest("Image is too large".into()));
    }
    Ok(to_response(crate::scrape::scrape_image(image_base64, mime_type).await?))
}

fn to_response(draft: crate::scrape::DraftRecipe) -> ScrapedRecipeResponse {
    ScrapedRecipeResponse {
        title: draft.title,
        description: draft.description,
        ingredients: draft
            .ingredients
            .into_iter()
            .map(|ingredient| IngredientData {
                name: ingredient.name,
                quantity: ingredient.quantity,
                unit: ingredient.unit,
            })
            .collect(),
        steps: draft.steps,
        image_urls: draft.image_urls,
        prep_time: draft.prep_time,
        cook_time: draft.cook_time,
        tags: draft.tags,
    }
}
