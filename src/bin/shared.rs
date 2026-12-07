use anyhow::Result;

use ahe_ics::app::{AppState, init, serve};
use ahe_ics::config::SharedConfig;
use ahe_ics::web::shared_router;

#[tokio::main]
async fn main() -> Result<()> {
  init();
  let config = SharedConfig::from_env()?;
  let bind_addr = config.settings.bind_addr.clone();
  serve(&bind_addr, shared_router(AppState::new(config)?)).await
}
