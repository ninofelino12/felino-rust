pub mod dispatcher;
pub mod lifecycle;
pub mod registry;

pub use registry::PluginRegistry;

use async_trait::async_trait;
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub parameters: Value,
    pub sensitive: bool,
}

#[derive(Clone, Debug)]
pub struct PluginContext {
    pub config_dir: std::path::PathBuf,
}

#[async_trait]
pub trait Plugin: Send + Sync {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    fn description(&self) -> &str;
    fn commands(&self) -> Vec<String>;
    fn capabilities(&self) -> Vec<String>;
    fn tools(&self) -> Vec<ToolSpec>;
    async fn initialize(&mut self, ctx: &PluginContext) -> anyhow::Result<()>;
    async fn execute(&self, command: &str, args: &str, ctx: &PluginContext) -> anyhow::Result<String>;
    async fn shutdown(&mut self) -> anyhow::Result<()>;
}
