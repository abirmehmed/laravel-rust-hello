use laravel::prelude::*;
use laravel::validation::{Valid, Validate};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize, Validate)]
#[validate(anyone)]
pub struct GreetRequest {
    #[validate(required, max_length(50))]
    name: String,
}

pub async fn store(Valid(input): Valid<GreetRequest>) -> Json<serde_json::Value> {
    Json(json!({ "message": format!("Hello, {}!", input.name) }))
}
