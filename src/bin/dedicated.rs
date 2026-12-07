use anyhow::Result;

use ahe_ics::app::{AppState, init, serve};
use ahe_ics::config::Config;
use ahe_ics::web::router;

#[tokio::main]
async fn main() -> Result<()> {
  init();
  let config = Config::from_env()?;
  let bind_addr = config.settings.bind_addr.clone();
  serve(&bind_addr, router(AppState::new(config)?)).await
}
