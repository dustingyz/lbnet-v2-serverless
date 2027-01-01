use anyhow::Result;

pub async fn get_key(key: impl AsRef<str>) -> Result<String> {
    let name = std::env::var("AWS_LAMBDA_FUNCTION_NAME");
    // match name.as_deref() {
    //     Ok("_") => get_key_dbg(key).await,
    //     _ => get_key_lmd(key).await,
    // }
    match name {
        // cargo lambda watch
        Ok(ref s) if s == "_" => get_key_dbg(key).await,
        _ => get_key_lmd(key).await,
    }
}

async fn get_key_lmd(key: impl AsRef<str>) -> Result<String> {
    let config = aws_config::load_from_env().await;
    let client = aws_sdk_ssm::Client::new(&config);

    let resp = client
        .get_parameter()
        .name(key.as_ref())
        .with_decryption(true)
        .send()
        .await?;

    let val = resp
        .parameter()
        .and_then(|p| p.value())
        .expect("parameter value not found")
        .into();

    Ok(val)
}

async fn get_key_dbg(key: impl AsRef<str>) -> Result<String> {
    let home = std::env::var("HOME")?;
    let envp = std::path::PathBuf::from(home).join(".turso_env");
    let ph = dotenvy::from_filename(envp)?;
    println!("test: {:?}", ph);

    let key_str = match key.as_ref() {
        "/app/prod/turso-db-url" => "TURSO_DATABASE_URL",
        "/app/prod/turso-auth-token" => "TURSO_AUTH_TOKEN",
        _ => return Err(anyhow::anyhow!("key not found")),
    };

    let val = std::env::var(key_str)?;
    Ok(val)
}

#[cfg(test)]
mod test {

    use super::get_key_dbg;

    #[tokio::test]
    async fn test_env_get() {
        let url = get_key_dbg("/app/prod/turso-db-url").await.ok();
        let token = get_key_dbg("/app/prod/turso-auth-token").await.ok();

        assert!(url.unwrap_or("".into()).len() > 0);
        assert!(token.unwrap_or("".into()).len() > 0);
    }
}
