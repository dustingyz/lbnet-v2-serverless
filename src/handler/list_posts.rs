use anyhow::Result;
use axum::{extract::State, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use serde_json::from_str;
use turso_serverless::{Error, Row};

use crate::route::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub pid: String,
    pub user_id: String,
    pub slug: String,
    pub title: String,
    pub content: String,
    pub text_type: String,
    /// e.g. '["rust", "axum"]'
    pub tags: Vec<String>,
    pub is_display: bool,
    pub is_delete: bool,
    pub published_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl TryFrom<&Row> for Post {
    type Error = Error;

    fn try_from(row: &Row) -> Result<Self, Self::Error> {
        let pid: String = row.get(0)?;
        let user_id: String = row.get(1)?;
        let slug: String = row.get(2)?;
        let title: String = row.get(3)?;
        let content: String = row.get(4)?;
        let text_type: String = row.get(5)?;
        let tags_s: String = row.get(6)?;
        let tags: Vec<String> =
            from_str(&tags_s).map_err(|_| Error::Error("TAGS変換失敗".into()))?;
        let is_display: bool = row.get(7)?;
        let is_delete: bool = row.get(8)?;
        let published_at: Option<String> = row.get(9)?;
        let created_at: String = row.get(10)?;
        let updated_at: String = row.get(11)?;

        Ok(Self {
            pid,
            user_id,
            slug,
            title,
            content,
            text_type,
            tags,
            is_display,
            is_delete,
            published_at,
            created_at,
            updated_at,
        })
    }
}

type ErrResponse = (StatusCode, String);

pub async fn posts_list(
    state: State<AppState>,
) -> Result<(StatusCode, Json<Vec<Post>>), ErrResponse> {
    let ls = query_posts(state)
        .await
        .map_err(|msg| (StatusCode::INTERNAL_SERVER_ERROR, msg.to_string()))?;
    Ok((StatusCode::OK, Json(ls)))
}

async fn query_posts(State(mut state): State<AppState>) -> Result<Vec<Post>> {
    let db = state.get_db_client().await?.connect()?;
    let mut rs = db.query(SELECT_SQL, ()).await?;

    let mut posts: Vec<Post> = vec![];

    while let Some(row) = rs.next().await? {
        let post = Post::try_from(&row)?;
        posts.push(post);
    }
    Ok(posts)
}

const SELECT_SQL: &str = r#"
SELECT
  pid,
  user_id,
  slug,
  title,
  content,
  text_type,
  tags,
  is_display,
  is_delete,
  published_at,
  created_at,
  updated_at
FROM
  posts
"#;
