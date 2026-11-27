use super::HandlerContext;
use crate::platform::repository;

/// Every saved workflow run, most recently started first.
pub async fn api_workflow_runs_get(
  req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext { db, .. }: HandlerContext,
) -> uhttp::HandlerResult {
  if req.uri.query().is_some() {
    return res
      .status(400)
      .json(serde_json::json!({ "error": "unknown query parameters" }));
  }
  let workflow_runs = repository::list_workflow_runs(&db).await?;
  res
    .status(200)
    .json(serde_json::json!({ "workflow_runs": workflow_runs }))
}
