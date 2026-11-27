use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::LazyLock;

use rquickjs::ArrayBuffer;
use rquickjs::Ctx;
use rquickjs::Exception;
use rquickjs::Function;
use rquickjs::Object;
use rquickjs::prelude::Async;

use super::chain;

/// The body is held as bytes and as text while the script reads it, inside the script's heap.
const BODY_LIMIT: usize = 64 * 1024 * 1024;

static FOLLOW: LazyLock<reqwest::Result<reqwest::Client>> =
  LazyLock::new(|| reqwest::Client::builder().build());

static NO_FOLLOW: LazyLock<reqwest::Result<reqwest::Client>> = LazyLock::new(|| {
  reqwest::Client::builder()
    .redirect(reqwest::redirect::Policy::none())
    .build()
});

#[derive(Debug, thiserror::Error)]
enum FetchError {
  #[error("unable to create the HTTP client")]
  Client(#[source] &'static reqwest::Error),
  #[error("invalid method {method:?}")]
  Method {
    method: String,
    #[source]
    source: <reqwest::Method as FromStr>::Err,
  },
  #[error("invalid redirect mode {0:?}")]
  RedirectMode(String),
  #[error("redirected to {0} with redirect: \"error\"")]
  Redirected(String),
  #[error("response body is larger than {BODY_LIMIT} bytes")]
  BodyTooLarge,
  #[error("request failed")]
  Request(#[source] reqwest::Error),
}

struct Fetched {
  status: u16,
  status_text: &'static str,
  url: String,
  redirected: bool,
  headers: BTreeMap<String, String>,
  body: Vec<u8>,
}

pub(crate) fn fetch<'js>(js: &Ctx<'js>) -> rquickjs::Result<()> {
  js.globals().set(
    "__fetch__",
    Function::new(
      js.clone(),
      Async(
        |js: Ctx<'js>,
         url: String,
         method: String,
         headers: BTreeMap<String, String>,
         text: Option<String>,
         bytes: Option<Vec<u8>>,
         redirect: String| async move {
          let body = text.map(String::into_bytes).or(bytes);
          let fetched = send(&url, &method, headers, body, &redirect)
            .await
            .map_err(|error| Exception::throw_type(&js, &chain(&error)))?;
          let response = Object::new(js.clone())?;
          response.set("status", fetched.status)?;
          response.set("statusText", fetched.status_text)?;
          response.set("url", fetched.url)?;
          response.set("redirected", fetched.redirected)?;
          response.set("headers", fetched.headers)?;
          response.set("text", String::from_utf8_lossy(&fetched.body).as_ref())?;
          response.set("body", ArrayBuffer::new(js.clone(), fetched.body)?)?;
          Ok::<_, rquickjs::Error>(response)
        },
      ),
    )?
    .with_name("__fetch__")?,
  )?;
  js.eval(include_str!("fetch.js"))
}

async fn send(
  url: &str,
  method: &str,
  headers: BTreeMap<String, String>,
  body: Option<Vec<u8>>,
  redirect: &str,
) -> Result<Fetched, FetchError> {
  let client = match redirect {
    "follow" => &*FOLLOW,
    "error" | "manual" => &*NO_FOLLOW,
    other => return Err(FetchError::RedirectMode(other.to_owned())),
  };
  let client = client.as_ref().map_err(FetchError::Client)?;
  let method = reqwest::Method::from_str(method).map_err(|source| FetchError::Method {
    method: method.to_owned(),
    source,
  })?;

  let mut request = client.request(method, url);
  for (name, value) in headers {
    request = request.header(name, value);
  }
  if let Some(body) = body {
    request = request.body(body);
  }
  let request = request.build().map_err(FetchError::Request)?;
  let requested = request.url().clone();
  let mut response = client.execute(request).await.map_err(FetchError::Request)?;

  if redirect == "error" && response.status().is_redirection() {
    let location = response
      .headers()
      .get(reqwest::header::LOCATION)
      .map_or_default(|location| String::from_utf8_lossy(location.as_bytes()).into_owned());
    return Err(FetchError::Redirected(location));
  }

  let mut headers = BTreeMap::<String, String>::new();
  for (name, value) in response.headers() {
    let value = String::from_utf8_lossy(value.as_bytes());
    match headers.get_mut(name.as_str()) {
      Some(joined) => {
        joined.push_str(", ");
        joined.push_str(&value);
      }
      None => {
        headers.insert(name.as_str().to_owned(), value.into_owned());
      }
    }
  }

  let mut body = Vec::new();
  while let Some(chunk) = response.chunk().await.map_err(FetchError::Request)? {
    if body
      .len()
      .checked_add(chunk.len())
      .is_none_or(|len| len > BODY_LIMIT)
    {
      return Err(FetchError::BodyTooLarge);
    }
    body.extend_from_slice(&chunk);
  }

  Ok(Fetched {
    status: response.status().as_u16(),
    status_text: response.status().canonical_reason().unwrap_or(""),
    url: response.url().to_string(),
    redirected: response.url() != &requested,
    headers,
    body,
  })
}
