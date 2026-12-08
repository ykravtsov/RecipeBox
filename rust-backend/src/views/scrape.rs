use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct ScrapeRequest {
    pub url: String,
}

#[derive(Deserialize)]
pub struct PhotoImportRequest {
    pub image_base64: String,
    #[serde(default)]
    pub mime_type: Option<String>,
}

#[derive(Serialize)]
pub struct IngredientData {
    pub name: String,
    pub quantity: f64,
    pub unit: String,
}

#[derive(Serialize)]
pub struct ScrapedRecipeResponse {
    pub title: String,
    pub description: String,
    pub ingredients: Vec<IngredientData>,
    pub steps: Vec<String>,
    pub image_urls: Vec<String>,
    pub prep_time: Option<i32>,
    pub cook_time: Option<i32>,
    pub tags: Option<Vec<String>>,
}
