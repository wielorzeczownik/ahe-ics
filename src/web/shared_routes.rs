use std::num::NonZeroU32;
use std::sync::LazyLock;

use axum::extract::State;
use axum::routing::post;
use axum::{Form, Router};
use governor::{DefaultDirectRateLimiter, Quota, RateLimiter};
use serde::Deserialize;
use tracing::warn;

use crate::api::ApiStatusError;
use crate::app::AppState;
use crate::config::SharedConfig;
use crate::web::AppError;
use crate::web::routes::calendar_routes;

#[derive(Deserialize)]
struct LinkForm {
  username: String,
  password: String,
  token: Option<String>,
}

/// WPS logins `POST /link` may attempt per minute, across all clients.
const LINK_LOGINS_PER_MINUTE: NonZeroU32 = NonZeroU32::new(10).expect("non-zero");

/// One counter for everybody: behind Cloudflare every client shares a few
/// addresses and the real-ip header is client-controlled, so a per-IP limit
/// would be easy to dodge. Keeps the server from being a WPS password oracle.
static LINK_BRAKE: LazyLock<DefaultDirectRateLimiter> =
  LazyLock::new(|| RateLimiter::direct(Quota::per_minute(LINK_LOGINS_PER_MINUTE)));

/// Builds the HTTP router for the shared binary
pub fn shared_router(state: AppState<SharedConfig>) -> Router {
  calendar_routes(&state)
    .route("/link", post(create_link))
    .with_state(state)
}

/// Checks the credentials against WPS and returns a calendar path with them
/// sealed into `c`. Taken as a form body so they never land in a URL.
async fn create_link(
  State(state): State<AppState<SharedConfig>>,
  Form(form): Form<LinkForm>,
) -> Result<String, AppError> {
  let calendar_token = &state.config.settings.calendar_token;
  let token = form.token.filter(|token| !token.is_empty());
  if let Some(expected) = calendar_token
    && !token.as_deref().is_some_and(|token| expected.verify(token))
  {
    warn!("unauthorized: invalid calendar token on link creation");
    return Err(AppError::unauthorized("invalid calendar token"));
  }

  if form.username.is_empty() || form.password.is_empty() {
    return Err(AppError::bad_request("username and password are required"));
  }

  if LINK_BRAKE.check().is_err() {
    warn!("link creation rate limit hit");
    return Err(AppError::too_many_requests(
      "too many link requests, try again in a minute",
    ));
  }

  if let Err(error) = state
    .token_cache
    .get_or_login(&form.username, &form.password, &state.api)
    .await
  {
    // Only a 4xx from WPS means the credentials were rejected. Transport
    // errors, bad JSON and WPS outages are not the user's fault.
    let rejected = error
      .downcast_ref::<ApiStatusError>()
      .is_some_and(|status| status.status.is_client_error());
    if !rejected {
      return Err(AppError::from(error));
    }
    warn!("WPS login failed on link creation");
    return Err(AppError::unauthorized(
      "WPS login failed, check username and password",
    ));
  }

  let sealed = state.config.link_key.seal(&form.username, &form.password)?;
  let mut params = vec![("c", sealed.as_str())];
  if calendar_token.is_some()
    && let Some(token) = &token
  {
    params.push(("token", token));
  }
  let query = serde_urlencoded::to_string(params).map_err(anyhow::Error::from)?;

  Ok(format!("/calendar.ics?{query}\n"))
}
