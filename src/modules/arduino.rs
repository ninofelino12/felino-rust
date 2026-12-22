use crate::plugin_manager::{Plugin, PluginContext, ToolSpec};
use async_trait::async_trait;

pub struct ArduinoPlugin;
impl ArduinoPlugin { pub fn new() -> Self { Self } }
#[async_trait]
impl Plugin for ArduinoPlugin {
    fn id(&self) -> &str { "arduino" }
    fn name(&self) -> &str { "Arduino" }
    fn version(&self) -> &str { "0.1.0" }
    fn description(&self) -> &str { "Arduino workflow" }
    fn commands(&self) -> Vec<String> { vec!["/arduino".to_string()] }
    fn capabilities(&self) -> Vec<String> { vec!["iot".to_string()] }
    fn tools(&self) -> Vec<ToolSpec> { vec![] }
    async fn initialize(&mut self, _ctx: &PluginContext) -> anyhow::Result<()> { Ok(()) }
    async fn execute(&self, command: &str, args: &str, _ctx: &PluginContext) -> anyhow::Result<String> {
        Ok(format!("arduino: {} {}", command, args))
    }
    async fn shutdown(&mut self) -> anyhow::Result<()> { Ok(()) }
}
impl Default for ArduinoPlugin { fn default() -> Self { Self::new() } }
