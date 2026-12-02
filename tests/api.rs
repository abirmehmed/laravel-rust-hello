use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn greet_returns_a_message(app: Application) {
    app.post("/api/greet")
        .json(json!({ "name": "Lib" }))
        .await
        .assert_ok()
        .assert_json(json!({ "message": "Hello, Lib!" }));
}

#[laravel::test]
async fn greet_requires_a_name(app: Application) {
    app.post("/api/greet")
        .json(json!({}))
        .await
        .assert_unprocessable();
}
