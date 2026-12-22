pub mod client;
pub mod manager;
pub mod prompts;
pub mod resources;
pub mod tools;
pub mod transport;

pub use manager::McpManager;

use crate::plugin_manager::{Plugin, PluginContext, ToolSpec};
use async_trait::async_trait;
use tokio::sync::Mutex;

pub struct McpPlugin {
    pub manager: Mutex<McpManager>,
}

impl McpPlugin {
    pub fn new() -> Self {
        Self { manager: Mutex::new(McpManager::new()) }
    }
}

#[async_trait]
impl Plugin for McpPlugin {
    fn id(&self) -> &str { "mcp" }
    fn name(&self) -> &str { "MCP" }
    fn version(&self) -> &str { "0.1.0" }
    fn description(&self) -> &str { "MCP client integration" }
    fn commands(&self) -> Vec<String> { vec!["/mcp".to_string()] }
    fn capabilities(&self) -> Vec<String> { vec!["mcp".to_string()] }
    fn tools(&self) -> Vec<ToolSpec> {
        // Sync access without blocking runtime: try_lock, fallback empty
        if let Ok(m) = self.manager.try_lock() {
            m.discovered_tools()
        } else {
            Vec::new()
        }
    }
    async fn initialize(&mut self, _ctx: &PluginContext) -> anyhow::Result<()> { Ok(()) }
    async fn execute(&self, _command: &str, args: &str, _ctx: &PluginContext) -> anyhow::Result<String> {
        // args: "add stdio <cmd> ..." simplified: "connect stdio <command>" 
        let parts: Vec<&str> = args.split_whitespace().collect();
        if parts.is_empty() {
            return Ok("mcp commands: list, connect stdio <cmd>, connect http <url>, tools, resources, prompts".to_string());
        }
        match parts[0] {
            "list" => {
                let m = self.manager.lock().await;
                Ok(m.list_servers())
            }
            "connect" => {
                if parts.len() < 3 { return Err(anyhow::anyhow!("usage: connect stdio <cmd> | connect http <url>")); }
                let transport = parts[1];
                let target = parts[2..].join(" ");
                let mut m = self.manager.lock().await;
                m.connect(transport, &target).await
            }
            "tools" => {
                let m = self.manager.lock().await;
                Ok(format!("{:?}", m.discovered_tools().iter().map(|t| t.name.clone()).collect::<Vec<_>>()))
            }
            "resources" => {
                let m = self.manager.lock().await;
                Ok(m.list_resources())
            }
            "prompts" => {
                let m = self.manager.lock().await;
                Ok(m.list_prompts())
            }
            "call" => {
                if parts.len() < 3 { return Err(anyhow::anyhow!("usage: call <tool> <json>")); }
                let tool = parts[1];
                let args_json = parts[2..].join(" ");
                let mut m = self.manager.lock().await;
                m.call_tool(tool, &args_json).await
            }

            _ => Ok(format!("unknown mcp subcommand: {}", parts[0])),
        }
    }
    async fn shutdown(&mut self) -> anyhow::Result<()> { Ok(()) }
}
impl Default for McpPlugin { fn default() -> Self { Self::new() } }
