mod aws_ssm;
mod route;
mod handler;

use anyhow::Result;
use lambda_http::{run, tracing, Error};

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();

    let router = route::route().await?;

    run(router).await
}
