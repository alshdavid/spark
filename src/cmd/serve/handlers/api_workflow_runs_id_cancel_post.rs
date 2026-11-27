use super::HandlerContext;
use crate::platform::repository;
use crate::platform::repository::LogLevel;

/// Asks the run going on to stop. It then ends with status `cancelled`.
pub async fn api_workflow_runs_id_cancel_post(
  req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext {
    db, workflow_runs, ..
  }: HandlerContext,
) -> uhttp::HandlerResult {
  let Some(id) = req
    .params
    .get("id")
    .filter(|id| uuid::Uuid::parse_str(id).is_ok())
  else {
    return res
      .status(400)
      .json(serde_json::json!({ "error": "id is not a UUID" }));
  };

  let token = workflow_runs.lock().get(id).cloned();
  if let Some(token) = token {
    token.cancel();
    if let Err(error) =
      repository::append_workflow_run_log(&db, id, None, LogLevel::Info, &"cancel requested".into())
        .await
    {
      eprintln!("workflow run {id}: unable to log the cancel request: {error}");
    }
    return res.status(202).json(serde_json::json!({ "id": id }));
  }

  if repository::get_workflow_run(&db, id, 0).await?.is_some() {
    return res
      .status(409)
      .json(serde_json::json!({ "error": format!("workflow run {id} has already finished") }));
  }
  res
    .status(404)
    .json(serde_json::json!({ "error": format!("unknown workflow run {id}") }))
}
