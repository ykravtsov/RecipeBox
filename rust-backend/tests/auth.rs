mod common;

use axum::http::StatusCode;

#[tokio::test]
async fn register_and_login() {
    let app = common::app().await;
    let email = format!("cargo-test-{}@example.com", uuid::Uuid::new_v4());
    let credentials = format!(r#"{{"email":"{email}","password":"Test123!"}}"#);

    let registered = common::send(&app, "POST", "/auth/register", None, Some(&credentials)).await;
    assert_eq!(registered.status(), StatusCode::OK);
    let register_body = common::json_body(registered).await;
    assert!(register_body["token"].as_str().unwrap().len() > 10);

    let logged_in = common::send(&app, "POST", "/auth/login", None, Some(&credentials)).await;
    assert_eq!(logged_in.status(), StatusCode::OK);
    assert!(common::json_body(logged_in).await["token"].as_str().unwrap().len() > 10);
}

#[tokio::test]
async fn recipes_require_a_token() {
    let app = common::app().await;
    let unauthenticated = common::send(&app, "GET", "/recipes", None, None).await;
    assert_eq!(unauthenticated.status(), StatusCode::UNAUTHORIZED);
}
