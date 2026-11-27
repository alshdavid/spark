use super::HandlerContext;
use super::WorkflowResponse;
use crate::platform::repository;
use crate::platform::workflow_files;
use crate::platform::workflow_files::Workflow;
use crate::platform::workflow_files::WorkflowLink;
use crate::platform::workflow_files::WorkflowNode;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkflowRequest {
  name: String,
  nodes: Vec<WorkflowNode>,
  links: Vec<WorkflowLink>,
}

/// Saves a new workflow, draft or not, with a fresh webhook token, then returns it.
pub async fn api_workflows_post(
  mut req: uhttp::Request,
  res: uhttp::Response,
  HandlerContext {
    db, workflows_dir, ..
  }: HandlerContext,
) -> uhttp::HandlerResult {
  let request = match uhttp::body::json::<WorkflowRequest>(&mut req.body).await {
    Ok(request) => request,
    Err(error) => {
      return res
        .status(400)
        .json(serde_json::json!({ "error": format!("invalid request body: {error}") }));
    }
  };

  let workflow = Workflow {
    id: uuid::Uuid::new_v4().to_string(),
    name: request.name,
    nodes: request.nodes,
    links: request.links,
  };

  workflow_files::create(&workflows_dir, &workflow).await?;
  let webhook_token = repository::get_or_create_webhook_token(&db, &workflow.id).await?;
  res.status(201).json(WorkflowResponse {
    workflow,
    webhook_token,
  })
}
