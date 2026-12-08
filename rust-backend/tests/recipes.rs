mod common;

use axum::http::StatusCode;

#[tokio::test]
async fn recipe_api_flow() {
    let app = common::app().await;
    let email = format!("cargo-test-{}@example.com", uuid::Uuid::new_v4());
    let credentials = format!(r#"{{"email":"{email}","password":"Test123!"}}"#);

    let logged_in = common::send(&app, "POST", "/auth/register", None, Some(&credentials)).await;
    assert_eq!(logged_in.status(), StatusCode::OK);
    let token = common::json_body(logged_in).await["token"]
        .as_str()
        .unwrap()
        .to_string();

    let recipe = r#"{"title":"Test Recipe","ingredients":[{"name":"flour","quantity":"1 cup","unit":"cups"}],"steps":["Mix ingredients","Bake at 350F"],"tags":["dessert","baking"],"description":"A simple test recipe"}"#;
    let created = common::send(&app, "POST", "/recipes", Some(&token), Some(recipe)).await;
    assert_eq!(created.status(), StatusCode::OK);
    let created_body = common::json_body(created).await;
    let recipe_id = created_body["id"].as_str().unwrap().to_string();
    assert_eq!(created_body["title"], "Test Recipe");

    let listed = common::send(&app, "GET", "/recipes", Some(&token), None).await;
    assert_eq!(listed.status(), StatusCode::OK);
    let listed_body = common::json_body(listed).await;
    assert!(listed_body
        .as_array()
        .unwrap()
        .iter()
        .any(|recipe| recipe["id"] == recipe_id));

    let found = common::send(
        &app,
        "GET",
        "/recipes/search?tags=dessert",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(found.status(), StatusCode::OK);
    let found_body = common::json_body(found).await;
    assert!(found_body
        .as_array()
        .unwrap()
        .iter()
        .any(|recipe| recipe["id"] == recipe_id));

    let missed = common::send(
        &app,
        "GET",
        "/recipes/search?tags=not-a-real-tag",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(missed.status(), StatusCode::OK);
    let missed_body = common::json_body(missed).await;
    assert!(missed_body
        .as_array()
        .unwrap()
        .iter()
        .all(|recipe| recipe["id"] != recipe_id));

    let update = r#"{"title":"Updated Test Recipe","ingredients":[{"name":"flour","quantity":"2 cups","unit":"cups"}],"steps":["Mix ingredients well","Bake at 375F"],"tags":["dessert","baking","updated"],"description":"An updated test recipe"}"#;
    let updated = common::send(
        &app,
        "PUT",
        &format!("/recipes/{recipe_id}"),
        Some(&token),
        Some(update),
    )
    .await;
    assert_eq!(updated.status(), StatusCode::OK);
    assert_eq!(common::json_body(updated).await["title"], "Updated Test Recipe");

    let deleted = common::send(
        &app,
        "DELETE",
        &format!("/recipes/{recipe_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);

    let after_delete = common::send(&app, "GET", "/recipes", Some(&token), None).await;
    let after_delete_body = common::json_body(after_delete).await;
    assert!(after_delete_body
        .as_array()
        .unwrap()
        .iter()
        .all(|recipe| recipe["id"] != recipe_id));
}
