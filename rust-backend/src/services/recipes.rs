use std::collections::HashMap;

use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use uuid::Uuid;

use crate::services::auth::Claims;
use crate::error::AppError;
use crate::models::{ActiveModel, Column, Entity, Model};
use crate::views::recipe::{CreateRecipe, RecipeResponse};

pub async fn list(db: &DatabaseConnection, claims: &Claims) -> Result<Vec<RecipeResponse>, AppError> {
    let user_id = user_id(claims)?;
    let recipes = Entity::find().filter(Column::UserId.eq(user_id)).all(db).await?;
    recipes.into_iter().map(to_response).collect::<Result<Vec<_>, _>>().map_err(AppError::from)
}

pub async fn get(db: &DatabaseConnection, claims: &Claims, id: Uuid) -> Result<RecipeResponse, AppError> {
    let user_id = user_id(claims)?;
    let model = Entity::find_by_id(id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("Recipe not found".into()))?;
    if model.user_id != user_id {
        return Err(AppError::Forbidden("Not allowed to access this recipe".into()));
    }
    Ok(to_response(model)?)
}

pub async fn create(
    db: &DatabaseConnection,
    claims: &Claims,
    payload: CreateRecipe,
) -> Result<RecipeResponse, AppError> {
    let recipe = ActiveModel {
        id: Set(Uuid::new_v4()),
        user_id: Set(user_id(claims)?),
        title: Set(payload.title),
        ingredients: Set(json_value(&payload.ingredients)?),
        steps: Set(json_value(&payload.steps)?),
        description: Set(payload.description),
        image_url: Set(payload.image_url),
        tags: Set(optional_json(&payload.tags)?),
        prep_time: Set(payload.prep_time),
        cook_time: Set(payload.cook_time),
        ..Default::default()
    };
    Ok(to_response(recipe.insert(db).await?)?)
}

pub async fn update(
    db: &DatabaseConnection,
    claims: &Claims,
    id: Uuid,
    payload: CreateRecipe,
) -> Result<RecipeResponse, AppError> {
    let user_id = user_id(claims)?;
    let recipe_model = Entity::find_by_id(id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("Recipe not found".into()))?;
    if recipe_model.user_id != user_id {
        return Err(AppError::Forbidden("Not allowed to update this recipe".into()));
    }

    let mut recipe: ActiveModel = recipe_model.into();
    recipe.title = Set(payload.title);
    recipe.ingredients = Set(json_value(&payload.ingredients)?);
    recipe.steps = Set(json_value(&payload.steps)?);
    recipe.description = Set(payload.description);
    recipe.image_url = Set(payload.image_url);
    recipe.tags = Set(optional_json(&payload.tags)?);
    recipe.prep_time = Set(payload.prep_time);
    recipe.cook_time = Set(payload.cook_time);
    Ok(to_response(recipe.update(db).await?)?)
}

pub async fn search(
    db: &DatabaseConnection,
    claims: &Claims,
    params: &HashMap<String, String>,
) -> Result<Vec<RecipeResponse>, AppError> {
    let user_id = user_id(claims)?;
    let search_tags = split_query(params.get("tags"));
    let search_ingredients = split_query(params.get("ingredients"));
    let recipes = Entity::find().filter(Column::UserId.eq(user_id)).all(db).await?;

    let mut responses = Vec::new();
    for model in recipes {
        let recipe = to_response(model)?;
        if matches_filters(&recipe, &search_tags, &search_ingredients) {
            responses.push(recipe);
        }
    }
    Ok(responses)
}

pub async fn delete(db: &DatabaseConnection, claims: &Claims, id: Uuid) -> Result<(), AppError> {
    let user_id = user_id(claims)?;
    let recipe = Entity::find_by_id(id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("Recipe not found".into()))?;
    if recipe.user_id != user_id {
        return Err(AppError::Forbidden("Not allowed to delete this recipe".into()));
    }
    Entity::delete_by_id(id).exec(db).await?;
    Ok(())
}

fn user_id(claims: &Claims) -> Result<Uuid, AppError> {
    Ok(Uuid::parse_str(&claims.sub)?)
}

fn json_value<T: serde::Serialize>(value: &T) -> Result<serde_json::Value, sea_orm::DbErr> {
    serde_json::to_value(value).map_err(|_| sea_orm::DbErr::Custom("Serialization error".to_string()))
}

fn optional_json<T: serde::Serialize>(value: &Option<T>) -> Result<Option<serde_json::Value>, sea_orm::DbErr> {
    value.as_ref().map(json_value).transpose()
}

fn to_response(model: Model) -> Result<RecipeResponse, sea_orm::DbErr> {
    let ingredients = serde_json::from_value(model.ingredients)
        .map_err(|_| sea_orm::DbErr::Custom("Deserialization error".to_string()))?;
    let steps = serde_json::from_value(model.steps)
        .map_err(|_| sea_orm::DbErr::Custom("Deserialization error".to_string()))?;
    let tags = model
        .tags
        .map(|tags| {
            serde_json::from_value(tags).map_err(|_| sea_orm::DbErr::Custom("Deserialization error".to_string()))
        })
        .transpose()?;
    Ok(RecipeResponse {
        id: model.id,
        user_id: model.user_id,
        title: model.title,
        ingredients,
        steps,
        description: model.description,
        image_url: model.image_url,
        tags,
        prep_time: model.prep_time,
        cook_time: model.cook_time,
        created_at: model.created_at,
    })
}

fn split_query(value: Option<&String>) -> Option<Vec<String>> {
    value
        .map(|raw| {
            raw.split(',')
                .map(|part| part.trim().to_lowercase())
                .filter(|part| !part.is_empty() && part.len() <= 50)
                .collect::<Vec<_>>()
        })
        .filter(|parts| !parts.is_empty())
}

fn matches_filters(
    recipe: &RecipeResponse,
    search_tags: &Option<Vec<String>>,
    search_ingredients: &Option<Vec<String>>,
) -> bool {
    let terms: Vec<&String> = search_tags
        .iter()
        .flatten()
        .chain(search_ingredients.iter().flatten())
        .collect();
    if terms.is_empty() {
        return true;
    }

    let title = recipe.title.to_lowercase();
    if terms.iter().any(|term| title.contains(term.as_str())) {
        return true;
    }

    if let Some(tags) = &recipe.tags {
        let tags_lower: Vec<String> = tags.iter().map(|tag| tag.to_lowercase()).collect();
        if terms.iter().any(|term| tags_lower.iter().any(|tag| tag.contains(term.as_str()))) {
            return true;
        }
    }

    let names: Vec<String> = recipe
        .ingredients
        .iter()
        .map(|ingredient| ingredient.name.to_lowercase())
        .collect();
    terms.iter().any(|term| names.iter().any(|name| name.contains(term.as_str())))
}
