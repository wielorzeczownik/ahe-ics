mod exams;

use std::fmt;

use anyhow::{Context, Result};
use chrono::NaiveDate;
use reqwest::{Client, RequestBuilder, StatusCode};
use serde::de::DeserializeOwned;
use tracing::debug;

use crate::models::{ExamEvent, PlanItem, StudentData, StudentIndex, TokenResponse};

/// WPS API host, shared by every endpoint call.
const API_BASE_URL: &str = "https://wpsapi.ahe.lodz.pl";
const USER_AGENT: &str = concat!("ahe-ics/", env!("CARGO_PKG_VERSION"));

const API_LOGIN_PATH: &str = "/api/Profil/zaloguj";
const LOGIN_ROLE_ID: &str = "2";
const LOGIN_GRANT_TYPE: &str = "password";
const API_STUDENT_PATH: &str = "/api/Student/GetDaneStudenta";
const API_STUDENT_INDEXES_PATH: &str = "/api/Indeks/GETPobierzListeIndeksowDlaStudenta";
const API_PLAN_PATH: &str = "/api/PlanyZajec/GETPlanSzczegolowy";

/// WPS answered with a non-success status. Kept typed so callers can tell a
/// rejected request (4xx) from an upstream outage (5xx).
#[derive(Debug)]
pub struct ApiStatusError {
  pub status: StatusCode,
  label: &'static str,
  body: String,
}

impl fmt::Display for ApiStatusError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "{} failed: {} body={}",
      self.label, self.status, self.body
    )
  }
}

impl std::error::Error for ApiStatusError {}

#[derive(Clone)]
pub struct ApiClient {
  http: Client,
}

impl ApiClient {
  /// Creates a new API client with a configured user-agent.
  ///
  /// # Errors
  ///
  /// Returns an error if the underlying HTTP client cannot be built.
  pub fn new() -> Result<Self> {
    let http = Client::builder().user_agent(USER_AGENT).build()?;
    Ok(Self { http })
  }

  /// Logs into the WPS API and returns an access token payload.
  ///
  /// # Errors
  ///
  /// Returns an error if the request fails or the credentials are rejected.
  pub async fn login(&self, username: &str, password: &str) -> Result<TokenResponse> {
    let request = self
      .http
      .post(format!("{API_BASE_URL}{API_LOGIN_PATH}"))
      .form(&[
        ("username", username),
        ("password", password),
        ("roleID", LOGIN_ROLE_ID),
        ("grant_type", LOGIN_GRANT_TYPE),
      ]);
    send_json(request, API_LOGIN_PATH, "login").await
  }

  /// Fetches the detailed schedule plan for a student in a date range.
  ///
  /// # Errors
  ///
  /// Returns an error if the request fails or the response cannot be parsed.
  pub async fn get_plan(
    &self,
    access_token: &str,
    student_id: i64,
    from: NaiveDate,
    to: NaiveDate,
  ) -> Result<Vec<PlanItem>> {
    let query = format!(
      "CzyNieaktywnePlany=0&DataDo={}&DataOd={}&StudentID={student_id}&loader=none",
      to.format("%Y-%m-%d"),
      from.format("%Y-%m-%d"),
    );
    self
      .get_json(access_token, API_PLAN_PATH, &query, "plan")
      .await
  }

  /// Fetches the current student's data (includes `IDStudent`).
  ///
  /// # Errors
  ///
  /// Returns an error if the request fails or the response cannot be parsed.
  pub async fn get_student_data(&self, access_token: &str) -> Result<StudentData> {
    self
      .get_json(access_token, API_STUDENT_PATH, "", "student data")
      .await
  }

  /// Fetches indeks entries for the current student.
  ///
  /// # Errors
  ///
  /// Returns an error if the request fails or the response cannot be parsed.
  pub async fn get_student_indexes(&self, access_token: &str) -> Result<Vec<StudentIndex>> {
    self
      .get_json(
        access_token,
        API_STUDENT_INDEXES_PATH,
        "",
        "student indexes",
      )
      .await
  }

  /// Fetches exam events for a student's index in the selected date range.
  ///
  /// # Errors
  ///
  /// Returns an error if the request fails or the response cannot be parsed.
  pub async fn get_exams(
    &self,
    access_token: &str,
    index_id: i64,
    section_name: Option<&str>,
    from: NaiveDate,
    to: NaiveDate,
  ) -> Result<Vec<ExamEvent>> {
    exams::get_exams(self, access_token, index_id, section_name, from, to).await
  }

  /// Authenticated GET of `path?query`, decoded as JSON.
  async fn get_json<T: DeserializeOwned>(
    &self,
    access_token: &str,
    path: &str,
    query: &str,
    label: &'static str,
  ) -> Result<T> {
    let url = if query.is_empty() {
      format!("{API_BASE_URL}{path}")
    } else {
      format!("{API_BASE_URL}{path}?{query}")
    };
    send_json(self.http.get(url).bearer_auth(access_token), path, label).await
  }
}

async fn send_json<T: DeserializeOwned>(
  request: RequestBuilder,
  path: &str,
  label: &'static str,
) -> Result<T> {
  debug!("request {path}");
  let resp = request
    .send()
    .await
    .with_context(|| format!("{label} request failed"))?;

  let status = resp.status();
  if !status.is_success() {
    let body = resp.text().await.unwrap_or_default();
    return Err(
      ApiStatusError {
        status,
        label,
        body,
      }
      .into(),
    );
  }

  debug!(?status, "{label} ok");
  resp
    .json::<T>()
    .await
    .with_context(|| format!("invalid {label} json"))
}
