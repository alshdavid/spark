mod api_adapters_gitea_webhook_any;
mod api_adapters_github_update_dependencies_post;
mod api_adapters_github_webhook_any;
mod api_health_live_get;

use std::sync::Arc;

pub use api_adapters_gitea_webhook_any::api_adapters_gitea_webhook_any;
pub use api_adapters_github_update_dependencies_post::api_adapters_github_update_dependencies_post;
pub use api_adapters_github_webhook_any::api_adapters_github_webhook_any;
pub use api_health_live_get::api_health_live_get;

use super::config::Config;

#[derive(Clone)]
pub struct HandlerContext {
  pub config: Arc<Config>,
  pub http: reqwest::Client,
  pub spark_token: Arc<str>,
}
