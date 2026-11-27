use super::HandlerContext;
use crate::platform::repository;
use crate::platform::workflow_files;

pub async fn api_workflows_id_delete(
  req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext {
    db, workflows_dir, ..
  }: HandlerContext,
) -> uhttp::HandlerResult {
  let Some(id) = req
    .params
    .get("id")
    .filter(|id| workflow_files::is_valid_id(id))
  else {
    return res
      .status(400)
      .json(serde_json::json!({ "error": "invalid workflow id" }));
  };

  let deleted = workflow_files::delete(&workflows_dir, id).await?;
  repository::delete_workflow_data(&db, id).await?;
  if deleted {
    res.status(204).empty()
  } else {
    res
      .status(404)
      .json(serde_json::json!({ "error": format!("unknown workflow {id}") }))
  }
}
