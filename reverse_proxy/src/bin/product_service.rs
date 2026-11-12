use axum::{Json, Router, routing::get};

use serde_json::json;


async fn get_products() -> Json<serde_json::Value>{
   Json(json!({
        "service": "Product Service",
        "products": [
            {
                "id": 1,
                "name": "Laptop"
            },
            {
                "id": 2,
                "name": "Keyboard"
            }
        ]
    }))

}

#[tokio::main]
async fn main(){
    let app = Router::new().route("/products", get(get_products));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3002").await.unwrap();
        println!("Product Service running on port 3002");
    axum::serve(listener, app).await.unwrap();
}