use ring::rand::SecureRandom;
use sqlx::SqlitePool;

use super::RepositoryError;

pub(super) async fn migrate(pool: &SqlitePool) -> Result<(), RepositoryError> {
  sqlx::query(
    "CREATE TABLE IF NOT EXISTS workflow_webhooks (
      workflow_id TEXT PRIMARY KEY NOT NULL,
      token TEXT NOT NULL UNIQUE
    )",
  )
  .execute(pool)
  .await
  .map_err(RepositoryError::Migrate)?;
  Ok(())
}

pub(super) fn new_token() -> Result<String, RepositoryError> {
  let mut bytes = [0u8; 32];
  ring::rand::SystemRandom::new()
    .fill(&mut bytes)
    .map_err(|ring::error::Unspecified| RepositoryError::GenerateWebhookToken)?;
  Ok(hex::encode(bytes))
}

/// The workflow's webhook token, creating one the first time it is asked for.
pub async fn get_or_create_webhook_token(
  pool: &SqlitePool,
  workflow_id: &str,
) -> Result<String, RepositoryError> {
  sqlx::query("INSERT OR IGNORE INTO workflow_webhooks (workflow_id, token) VALUES (?, ?)")
    .bind(workflow_id)
    .bind(new_token()?)
    .execute(pool)
    .await
    .map_err(RepositoryError::SaveWebhookToken)?;
  sqlx::query_scalar("SELECT token FROM workflow_webhooks WHERE workflow_id = ?")
    .bind(workflow_id)
    .fetch_one(pool)
    .await
    .map_err(RepositoryError::GetWebhookToken)
}

/// The id of the workflow `token` addresses, or `None` if no workflow has it.
pub async fn get_workflow_id_by_webhook_token(
  pool: &SqlitePool,
  token: &str,
) -> Result<Option<String>, RepositoryError> {
  sqlx::query_scalar("SELECT workflow_id FROM workflow_webhooks WHERE token = ?")
    .bind(token)
    .fetch_optional(pool)
    .await
    .map_err(RepositoryError::GetWebhookToken)
}
