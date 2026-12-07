use std::net::SocketAddr;

use anyhow::Result;
use axum::Router;
use tracing_subscriber::EnvFilter;

use crate::api::ApiClient;
use crate::cache::{IcsCache, StudentContextCache, TokenCache, new_ics_cache};
use crate::config::ServerSettings;

#[derive(Clone)]
pub struct AppState<C: ServerSettings> {
  pub config: C,
  pub api: ApiClient,
  pub token_cache: TokenCache,
  pub student_context_cache: StudentContextCache,
  pub ics_cache: IcsCache,
}

impl<C: ServerSettings> AppState<C> {
  /// Builds the shared application state from the given configuration.
  ///
  /// # Errors
  ///
  /// Returns an error if the API client cannot be constructed.
  pub fn new(config: C) -> Result<Self> {
    Ok(Self {
      config,
      api: ApiClient::new()?,
      token_cache: TokenCache::default(),
      student_context_cache: StudentContextCache::default(),
      ics_cache: new_ics_cache(),
    })
  }
}

/// Loads `.env` and sets up logging. Call before reading the configuration.
pub fn init() {
  dotenvy::dotenv().ok();
  let filter =
    EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("ahe_ics=info,axum=info"));
  tracing_subscriber::fmt().with_env_filter(filter).init();
}

/// Serves `app` on `bind_addr` until the process exits.
///
/// # Errors
///
/// Returns an error if the address cannot be bound or the server fails.
pub async fn serve(bind_addr: &str, app: Router) -> Result<()> {
  let listener = tokio::net::TcpListener::bind(bind_addr).await?;
  println!("listening on http://{bind_addr}");
  axum::serve(
    listener,
    app.into_make_service_with_connect_info::<SocketAddr>(),
  )
  .await?;
  Ok(())
}
