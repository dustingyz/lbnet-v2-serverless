use std::sync::Arc;
use turso_serverless::{Builder, Database};

type TursoClient = Arc<Database>;

#[derive(Clone)]
pub struct AppState {
    pub turso_client: Option<TursoClient>,
    pub turso_url: String,
    pub turso_token: String,
}

impl AppState {
    async fn db_build(&mut self) -> anyhow::Result<()> {
        let db = Builder::new_remote(&self.turso_url)
            .with_auth_token(&self.turso_token)
            .build()
            .await?;
        self.turso_client = Some(Arc::new(db));
        Ok(())
    }

    pub async fn get_db_client(&mut self) -> anyhow::Result<TursoClient> {
        if self.turso_client.is_none(){
            self.db_build().await?;
            if let Some(client) = self.turso_client.clone() {
                return Ok(client);
            }

        } else {
            if let Some(client) = self.turso_client.clone() {
                return Ok(client);
            }
        }
        Err(anyhow::anyhow!("Failed to connect Turso cloud."))
    }

    pub fn new(turso_url: String, turso_token: String) -> Self {
        Self {
            turso_client: None,
            turso_url,
            turso_token,
        }
    }
}