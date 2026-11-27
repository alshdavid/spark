use super::RpcCommand;

#[derive(serde::Serialize)]
pub(crate) struct RpcRequest<'a> {
  pub(crate) id: &'a str,
  #[serde(flatten)]
  pub(crate) command: RpcCommand<'a>,
}
