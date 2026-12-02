use laravel::view::Html;
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/", async || {
        Html::raw(
            "<h1>Hello from Laravel Rust</h1>\
             <p>Try <a href=\"/api/version\">/api/version</a></p>",
        )
    });
}
