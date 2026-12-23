use anyhow::Result;
use axum::{routing::get, Router};
use lambda_http::{run, tracing, Error};

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();

    let router: Router = Router::new().route("/hello", get(async || "Hello, World!"));

    run(router).await
}
