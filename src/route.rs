mod app_state;

use std::fmt::Display;

use anyhow::Result;
use axum::{extract::State, http::StatusCode, routing::get, Router};

use crate::{aws_ssm::get_key, handler::posts_list};

pub use app_state::AppState;

pub async fn route() -> Result<Router> {
    let url = get_key("/app/prod/turso-db-url").await?;
    let tkn = get_key("/app/prod/turso-auth-token").await?;
    let state = app_state::AppState::new(url, tkn);

    let router = Router::new()
        .route("/", get(async || "Hello, World!"))
        .route("/hello", get(async || "Hello, World!"))
        .route("/turso-test", get(turso_test))
        .route("/posts", get(posts_list))
        .with_state(state);
    Ok(router)
}

async fn turso_test(
    State(mut state): State<app_state::AppState>,
) -> Result<(StatusCode, String), (StatusCode, String)> {
    // todo: thiserror
    let conn = match state.get_db_client().await {
        Ok(rc) => rc.connect(),
        Err(msg) => return Err(dbg_map500(msg)),
    }
    .map_err(dbg_map500)?;

    let mut rs = conn
        .query("SELECT CURRENT_TIMESTAMP ", ())
        .await
        .map_err(dbg_map500)?;

    let Some(row) = rs.next().await.map_err(dbg_map500)? else {
        return Err((StatusCode::INTERNAL_SERVER_ERROR, "failed".into()));
    };

    let result = row.get::<String>(0).map_err(dbg_map500)?;
    Ok((StatusCode::OK, result))
}

fn dbg_map500<T>(msg: T) -> (StatusCode, String)
where
    T: Display,
{
    (StatusCode::INTERNAL_SERVER_ERROR, msg.to_string())
}
