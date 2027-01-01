use std::sync::Arc;
use tokio::sync::OnceCell;
use turso_serverless::{Builder, Database};

type TursoClient = Arc<Database>;

#[derive(Clone)]
pub struct AppState {
    pub turso_client: OnceCell<TursoClient>,
    pub turso_url: String,
    pub turso_token: String,
}

impl AppState {
    pub async fn get_db_client(&mut self) -> anyhow::Result<TursoClient> {
        let client = self
            .turso_client
            .get_or_try_init(async || {
                Builder::new_remote(&self.turso_url)
                    .with_auth_token(&self.turso_token)
                    .build()
                    .await
                    .map(Arc::new)
                    .map_err(anyhow::Error::from)
            })
            .await?;

        Ok(client.clone())
    }

    pub fn new(turso_url: String, turso_token: String) -> Self {
        Self {
            turso_client: OnceCell::new(),
            turso_url,
            turso_token,
        }
    }
}
