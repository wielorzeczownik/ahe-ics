use anyhow::Result;

use super::types::LinkKey;
use super::{CalendarSettings, ServerSettings};

/// Shared configuration
#[derive(Clone, Debug)]
pub struct SharedConfig {
  pub settings: CalendarSettings,
  pub link_key: LinkKey,
}

impl SharedConfig {
  /// Loads the shared-mode configuration from environment variables.
  ///
  /// # Errors
  ///
  /// Returns an error if a required variable is missing or fails to parse.
  pub fn from_env() -> Result<Self> {
    Ok(Self {
      settings: CalendarSettings::from_env()?,
      link_key: super::parse::link_key()?,
    })
  }
}

impl ServerSettings for SharedConfig {
  fn settings(&self) -> &CalendarSettings {
    &self.settings
  }

  fn credentials(&self, link: Option<&str>) -> Option<(String, String)> {
    self.link_key.open(link?)
  }
}
