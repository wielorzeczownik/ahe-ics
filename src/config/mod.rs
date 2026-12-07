mod dedicated;
mod parse;
mod shared;
mod types;

use anyhow::Result;

pub use dedicated::Config;
pub use shared::SharedConfig;
pub use types::{CalendarLanguage, CalendarToken, LinkKey};

/// Server-level settings shared by the dedicated and shared binaries.
#[derive(Clone, Debug)]
pub struct CalendarSettings {
  pub bind_addr: String,
  pub calendar_past_days: i64,
  pub calendar_future_days: i64,
  pub calendar_token: Option<CalendarToken>,
  pub calendar_lang: CalendarLanguage,
  pub exams_enabled: bool,
  pub json_enabled: bool,
  pub real_ip_header: Option<String>,
}

impl CalendarSettings {
  fn from_env() -> Result<Self> {
    Ok(Self {
      bind_addr: parse::bind_addr(),
      calendar_past_days: parse::calendar_past_days()?,
      calendar_future_days: parse::calendar_future_days()?,
      calendar_token: parse::calendar_token()?,
      calendar_lang: parse::calendar_lang()?,
      exams_enabled: parse::exams_enabled()?,
      json_enabled: parse::json_enabled()?,
      real_ip_header: parse::real_ip_header()?,
    })
  }
}

/// What differs between the two binaries: where WPS credentials come from.
pub trait ServerSettings: Clone + Send + Sync + 'static {
  fn settings(&self) -> &CalendarSettings;

  /// WPS credentials for a calendar request. `link` is the sealed `c` query
  /// param; `None` means the request cannot be served.
  fn credentials(&self, link: Option<&str>) -> Option<(String, String)>;
}
