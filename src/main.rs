mod app;
mod config;
mod core;
mod installer;
mod modules;
mod plugin_manager;
mod secrets;
mod tui;

use anyhow::Result;
use app::App;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let mut app = App::new().await?;
    app.run().await?;
    Ok(())
}
