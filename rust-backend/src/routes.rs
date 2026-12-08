use axum::{routing::{get, post}, Router};
use sea_orm::DatabaseConnection;
use tower_http::cors::{Any, CorsLayer};

use crate::controllers::{auth, recipes, scrape};

pub fn build_router(db: DatabaseConnection) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/scrape-recipe", post(scrape::scrape_recipe))
        .route("/import-recipe-photo", post(scrape::import_recipe_photo))
        .route("/recipes", get(recipes::get_recipes).post(recipes::create_recipe))
        .route("/recipes/search", get(recipes::search_recipes))
        .route(
            "/recipes/:id",
            get(recipes::get_recipe)
                .put(recipes::update_recipe)
                .delete(recipes::delete_recipe),
        )
        .with_state(db)
        .layer(cors)
}
