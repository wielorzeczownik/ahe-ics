use std::fmt;
use std::net::SocketAddr;

use axum::http::HeaderMap;
use chrono::{Duration, NaiveDate};
use serde::Deserialize;
use tracing::{debug, info, warn};

use crate::app::AppState;
use crate::cache::{IcsCacheKey, credential_key};
use crate::config::ServerSettings;
use crate::ics::{calendar_id, render_calendar};
use crate::models::{ExamEvent, PlanItem};
use crate::web::AppError;
use crate::web::real_ip::{ClientIpSource, resolve_client_ip};

/// Query params of the calendar endpoints, for both binaries.
#[derive(Debug, Deserialize)]
pub(crate) struct CalendarQuery {
  /// Encrypted credentials minted by `POST /link` (shared binary only)
  #[serde(rename = "c")]
  link: Option<String>,
  from: Option<NaiveDate>,
  to: Option<NaiveDate>,
  token: Option<String>,
}

#[derive(Debug)]
pub(crate) struct CalendarRenderData {
  pub(crate) student_id: i64,
  pub(crate) calendar_id: String,
  pub(crate) from: NaiveDate,
  pub(crate) to: NaiveDate,
  pub(crate) plan: Vec<PlanItem>,
  pub(crate) exams: Vec<ExamEvent>,
}

struct CalendarRequestContext {
  token: String,
  student_id: i64,
  /// Opaque per-calendar id used in event UIDs, never the raw student id.
  calendar_id: String,
  index_id: Option<i64>,
  section_name: Option<String>,
  from: NaiveDate,
  to: NaiveDate,
}

impl fmt::Debug for CalendarRequestContext {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("CalendarRequestContext")
      .field("token", &"<redacted>")
      .field("student_id", &self.student_id)
      .field("calendar_id", &self.calendar_id)
      .field("index_id", &self.index_id)
      .field("section_name", &self.section_name)
      .field("from", &self.from)
      .field("to", &self.to)
      .finish()
  }
}

pub(crate) async fn render_calendar_ics<C: ServerSettings>(
  state: &AppState<C>,
  query: CalendarQuery,
  headers: &HeaderMap,
  addr: SocketAddr,
) -> Result<String, AppError> {
  let context = prepare_calendar_request_context(state, query, headers, addr).await?;

  let key = IcsCacheKey {
    student_id: context.student_id,
    from: context.from,
    to: context.to,
  };

  if let Some(cached) = state.ics_cache.get(&key).await {
    debug!("ics cache hit");
    return Ok(cached);
  }

  debug!("ics cache miss");
  let data = fetch_calendar_render_data(state, context).await?;
  let ics = render_calendar(
    &data.calendar_id,
    &data.plan,
    &data.exams,
    state.config.settings().calendar_lang,
  )?;

  state.ics_cache.insert(key, ics.clone()).await;

  Ok(ics)
}

pub(crate) async fn fetch_calendar_data<C: ServerSettings>(
  state: &AppState<C>,
  query: CalendarQuery,
  headers: &HeaderMap,
  addr: SocketAddr,
) -> Result<CalendarRenderData, AppError> {
  let context = prepare_calendar_request_context(state, query, headers, addr).await?;
  fetch_calendar_render_data(state, context).await
}

async fn prepare_calendar_request_context<C: ServerSettings>(
  state: &AppState<C>,
  query: CalendarQuery,
  headers: &HeaderMap,
  addr: SocketAddr,
) -> Result<CalendarRequestContext, AppError> {
  let (username, password) = state
    .config
    .credentials(query.link.as_deref())
    .ok_or_else(|| AppError::unauthorized("invalid or expired link"))?;
  let settings = state.config.settings();

  let peer_ip = addr.ip();
  let resolved_ip = resolve_client_ip(peer_ip, headers, settings.real_ip_header.as_deref());
  if matches!(resolved_ip.source, ClientIpSource::HeaderInvalid) {
    warn!(peer_ip = %peer_ip, ip_source = %resolved_ip.source, "real-ip header invalid, falling back to peer address");
  }
  info!(ip = %resolved_ip.ip, "calendar request");

  if let Some(expected) = &settings.calendar_token {
    let is_valid =
      extract_token(query.token.as_deref(), headers).is_some_and(|value| expected.verify(value));

    if !is_valid {
      warn!(ip = %resolved_ip.ip, "unauthorized: invalid calendar token");
      return Err(AppError::unauthorized("invalid calendar token"));
    }
  }

  let today = chrono::Local::now().date_naive();
  let from = query
    .from
    .unwrap_or_else(|| today - Duration::days(settings.calendar_past_days));
  let to = query
    .to
    .unwrap_or_else(|| today + Duration::days(settings.calendar_future_days));

  if to < from {
    return Err(AppError::bad_request("to must be >= from"));
  }

  let token = match state
    .token_cache
    .get_or_login(&username, &password, &state.api)
    .await
  {
    Ok(value) => value,
    Err(error) => {
      warn!(ip = %resolved_ip.ip, "WPS login failed");
      return Err(AppError::from(error));
    }
  };
  let student_context = state
    .student_context_cache
    .get_or_fetch(
      &username,
      &password,
      settings.exams_enabled,
      &state.api,
      &token,
    )
    .await?;

  Ok(CalendarRequestContext {
    token,
    calendar_id: calendar_id(
      &credential_key(&username, &password),
      student_context.student_id,
    ),
    student_id: student_context.student_id,
    index_id: student_context.index_id,
    section_name: student_context.section_name,
    from,
    to,
  })
}

/// Fetches the plan and exams in parallel. `index_id` is only set when exams
/// are enabled and the student cache resolved an index, and it already
/// logged why when it did not.
async fn fetch_calendar_render_data<C: ServerSettings>(
  state: &AppState<C>,
  context: CalendarRequestContext,
) -> Result<CalendarRenderData, AppError> {
  let plan = state
    .api
    .get_plan(&context.token, context.student_id, context.from, context.to);
  let exams = async {
    let Some(index_id) = context.index_id else {
      return Vec::new();
    };
    state
      .api
      .get_exams(
        &context.token,
        index_id,
        context.section_name.as_deref(),
        context.from,
        context.to,
      )
      .await
      .unwrap_or_else(|error| {
        warn!(
          context.student_id,
          error = %error,
          "failed to fetch exams, continuing with schedule only"
        );
        Vec::new()
      })
  };
  let (plan, exams) = tokio::join!(plan, exams);

  Ok(CalendarRenderData {
    student_id: context.student_id,
    calendar_id: context.calendar_id,
    from: context.from,
    to: context.to,
    plan: plan?,
    exams,
  })
}

fn extract_token<'a>(query_token: Option<&'a str>, headers: &'a HeaderMap) -> Option<&'a str> {
  let header_token = || {
    headers
      .get("x-calendar-token")
      .and_then(|value| value.to_str().ok())
  };
  let bearer_token = || {
    headers
      .get("authorization")
      .and_then(|value| value.to_str().ok())
      .and_then(|value| value.strip_prefix("Bearer "))
  };

  query_token.or_else(header_token).or_else(bearer_token)
}
