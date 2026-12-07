use std::net::SocketAddr;

use axum::Router;
use axum::extract::{ConnectInfo, Query, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use tracing::warn;

use crate::app::AppState;
use crate::config::{Config, ServerSettings};
use crate::web::AppError;
use crate::web::calendar::{CalendarQuery, fetch_calendar_data, render_calendar_ics};
use crate::web::dto::CalendarJsonResponse;

/// Routes both binaries serve. Each binary adds its own extras before `with_state`.
pub(crate) fn calendar_routes<C: ServerSettings>(state: &AppState<C>) -> Router<AppState<C>> {
  let router = Router::new()
    .route("/calendar.ics", get(calendar_ics::<C>))
    .route("/calendar/me.ics", get(calendar_ics::<C>))
    .route("/healthz", get(healthz))
    .fallback(not_found);

  if state.config.settings().json_enabled {
    router
      .route("/calendar.json", get(calendar_json::<C>))
      .route("/calendar/me.json", get(calendar_json::<C>))
  } else {
    router
  }
}

/// Builds the HTTP router for the self-hosted binary
pub fn router(state: AppState<Config>) -> Router {
  calendar_routes(&state)
    .route("/readyz", get(readyz))
    .with_state(state)
}

async fn not_found() -> impl IntoResponse {
  (StatusCode::NOT_FOUND, "Not Found")
}

async fn healthz() -> impl IntoResponse {
  StatusCode::NO_CONTENT
}

async fn calendar_ics<C: ServerSettings>(
  State(state): State<AppState<C>>,
  Query(query): Query<CalendarQuery>,
  headers: HeaderMap,
  ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Result<impl IntoResponse, AppError> {
  let ics = render_calendar_ics(&state, query, &headers, addr).await?;
  Ok(([(CONTENT_TYPE, "text/calendar; charset=utf-8")], ics))
}

async fn calendar_json<C: ServerSettings>(
  State(state): State<AppState<C>>,
  Query(query): Query<CalendarQuery>,
  headers: HeaderMap,
  ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Result<impl IntoResponse, AppError> {
  let data = fetch_calendar_data(&state, query, &headers, addr).await?;
  let body = serde_json::to_vec(&CalendarJsonResponse::from(data)).map_err(anyhow::Error::from)?;
  Ok(([(CONTENT_TYPE, "application/json; charset=utf-8")], body))
}

async fn readyz(State(state): State<AppState<Config>>) -> impl IntoResponse {
  let token = match state
    .token_cache
    .get_or_login(&state.config.username, &state.config.password, &state.api)
    .await
  {
    Ok(token) => token,
    Err(error) => {
      warn!(error = %error, "readiness check login failed");
      return (StatusCode::SERVICE_UNAVAILABLE, "upstream login failed");
    }
  };

  if let Err(error) = state.api.get_student_data(&token).await {
    warn!(error = %error, "readiness check student data failed");
    return (StatusCode::SERVICE_UNAVAILABLE, "upstream api unavailable");
  }

  (StatusCode::NO_CONTENT, "")
}
