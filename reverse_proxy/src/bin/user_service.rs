use axum::{Json, Router, routing::get};
use serde_json::json;

async fn get_users() -> Json<serde_json::Value> {
    Json(json!({
        "service": "User Service",
        "users": [
            {
                "id": 1,
                "name": "Somnath"
            },
            {
                "id":2,
                "name": "Rahul"
            }
        ]
    }))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/users", get(get_users));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    println!("User Service running on port 3001");

    axum::serve(listener, app).await.unwrap();
}

