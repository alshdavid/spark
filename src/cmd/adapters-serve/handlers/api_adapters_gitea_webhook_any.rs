use super::HandlerContext;

pub async fn api_adapters_gitea_webhook_any(
  _req: uhttp::Request,
  res: uhttp::Response,
  _: HandlerContext,
) -> uhttp::HandlerResult {
  res.status(204).empty()
}
