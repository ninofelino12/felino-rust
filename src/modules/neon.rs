use crate::plugin_manager::{Plugin, PluginContext, ToolSpec};
use async_trait::async_trait;
use serde_json::json;

pub struct NeonPlugin { enabled: bool }

impl NeonPlugin { pub fn new() -> Self { Self { enabled: false } } }

#[async_trait]
impl Plugin for NeonPlugin {
    fn id(&self) -> &str { "neon" }
    fn name(&self) -> &str { "Neon" }
    fn version(&self) -> &str { "0.1.0" }
    fn description(&self) -> &str { "PostgreSQL on Neon" }
    fn commands(&self) -> Vec<String> { vec!["/neon".to_string()] }
    fn capabilities(&self) -> Vec<String> { vec!["db".to_string()] }
    fn tools(&self) -> Vec<ToolSpec> {
        vec![ToolSpec {
            name: "neon_query".to_string(),
            description: "Run a SQL query on Neon".to_string(),
            parameters: json!({"type":"object","properties":{"sql":{"type":"string"}},"required":["sql"]}),
            sensitive: true,
        }]
    }
    async fn initialize(&mut self, _ctx: &PluginContext) -> anyhow::Result<()> { self.enabled = true; Ok(()) }
    async fn execute(&self, command: &str, args: &str, _ctx: &PluginContext) -> anyhow::Result<String> {
        Ok(format!("neon: {} {}", command, args))
    }
    async fn shutdown(&mut self) -> anyhow::Result<()> { Ok(()) }
}
impl Default for NeonPlugin { fn default() -> Self { Self::new() } }
