use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;

use super::config::Config;
use super::handlers;

const SPARK_TIMEOUT: Duration = Duration::from_secs(180);

#[derive(Debug, clap::Parser)]
pub struct AdaptersServeCommand {
  /// Address to bind the HTTP server to
  #[clap(long, default_value = "0.0.0.0")]
  pub address: std::net::IpAddr,
  /// Port to bind the HTTP server to
  #[clap(long, default_value_t = 8089)]
  pub port: u16,
  /// Spark home directory, containing `adapters.yml` [default: $HOME/.spark]
  #[clap(long, env = "SPARK_HOME")]
  pub spark_home_dir: Option<std::path::PathBuf>,
  /// Secret configured on the GitHub webhook to verify its deliveries, also accepted as a bearer token
  /// by the update-dependencies endpoint
  #[clap(long, env = "SPARK_TOKEN", hide_env_values = true)]
  pub spark_token: String,
}

pub async fn main(args: &AdaptersServeCommand) -> anyhow::Result<()> {
  let home_dir = match &args.spark_home_dir {
    Some(dir) => dir.clone(),
    None => std::env::home_dir()
      .context("Cannot resolve home directory, set SPARK_HOME")?
      .join(".spark"),
  };

  let config_path = home_dir.join("adapters.yml");
  let config_yaml = tokio::fs::read_to_string(&config_path)
    .await
    .with_context(|| format!("reading config {}", config_path.display()))?;
  let config: Config = serde_yaml_ng::from_str(&config_yaml)
    .with_context(|| format!("parsing config {}", config_path.display()))?;

  let http = reqwest::Client::builder()
    .timeout(SPARK_TIMEOUT)
    .build()
    .context("building HTTP client")?;

  let ctx = handlers::HandlerContext {
    config: Arc::new(config),
    http,
    spark_token: args.spark_token.as_str().into(),
  };

  let mut app = uhttp::Router::new(ctx).with(uhttp::middleware::logger_default);

  app.get("/api/healthy/live", handlers::api_health_live_get);
  app.any(
    "/api/adapters/gitea/webhook",
    handlers::api_adapters_gitea_webhook_any,
  );
  app.any(
    "/api/adapters/github/webhook",
    handlers::api_adapters_github_webhook_any,
  );
  app.post(
    "/api/adapters/github/update-dependencies",
    handlers::api_adapters_github_update_dependencies_post,
  );

  let server = uhttp::Server::builder()
    .handler(app.handler())
    .bind((args.address, args.port))
    .await?;

  println!("Serving on http://{}", server.local_addr());

  server.serve().await
}
