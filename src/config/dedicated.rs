use std::fmt;

use anyhow::{Context, Result};

use super::{CalendarSettings, ServerSettings};

/// Dedicated configuration
#[derive(Clone)]
pub struct Config {
  pub username: String,
  pub password: String,
  pub settings: CalendarSettings,
}

impl fmt::Debug for Config {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("Config")
      .field("username", &self.username)
      .field("password", &"<redacted>")
      .field("settings", &self.settings)
      .finish()
  }
}

impl Config {
  /// Loads the dedicated-mode configuration from environment variables.
  ///
  /// # Errors
  ///
  /// Returns an error if a required variable is missing or fails to parse.
  pub fn from_env() -> Result<Self> {
    let username = std::env::var("AHE_USERNAME").context("AHE_USERNAME is required")?;
    let password = std::env::var("AHE_PASSWORD").context("AHE_PASSWORD is required")?;

    Ok(Self {
      username,
      password,
      settings: CalendarSettings::from_env()?,
    })
  }
}

impl ServerSettings for Config {
  fn settings(&self) -> &CalendarSettings {
    &self.settings
  }

  fn credentials(&self, _link: Option<&str>) -> Option<(String, String)> {
    Some((self.username.clone(), self.password.clone()))
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::config::{CalendarLanguage, CalendarToken};

  fn sample() -> Config {
    Config {
      username: "jan.kowalski".to_string(),
      password: "super-tajne".to_string(),
      settings: CalendarSettings {
        bind_addr: "0.0.0.0:8080".to_string(),
        calendar_past_days: 60,
        calendar_future_days: 60,
        calendar_token: Some(CalendarToken::Plain("kalendarz-token".to_string())),
        calendar_lang: CalendarLanguage::Pl,
        exams_enabled: true,
        json_enabled: true,
        real_ip_header: None,
      },
    }
  }

  #[test]
  fn debug_never_prints_the_password() {
    let rendered = format!("{:?}", sample());

    assert!(!rendered.contains("super-tajne"), "leaked: {rendered}");
    // The nested token must be redacted by its own Debug as well
    assert!(!rendered.contains("kalendarz-token"), "leaked: {rendered}");
  }

  #[test]
  fn debug_keeps_the_non_secret_fields() {
    let rendered = format!("{:?}", sample());

    assert!(rendered.contains("jan.kowalski"));
    assert!(rendered.contains("0.0.0.0:8080"));
    assert!(rendered.contains("exams_enabled"));
  }
}
