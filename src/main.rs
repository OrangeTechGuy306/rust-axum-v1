use axum::{
    Router, routing::{get, post}
};
mod vehicle;

use crate::vehicle::{get_vehicle, post_vehicle};

#[tokio::main]
async fn main() {
    let router = Router::new()
        .route("/vehicle", get(get_vehicle))
        .route("/vehicle", post(post_vehicle));

    let address = "127.0.0.1:3000";

    let listener = tokio::net::TcpListener::bind(address).await.unwrap();

    axum::serve(listener, router).await.unwrap();
}


