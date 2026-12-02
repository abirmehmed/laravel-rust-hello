use laravel::prelude::*;
use serde_json::json;

use crate::http::greet;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/greet", greet::store);

    route.fallback(async || laravel::abort(404));
}
