use super::{PluginContext, PluginRegistry};

pub struct Dispatcher;

impl Dispatcher {
    pub async fn dispatch_command(
        reg: &PluginRegistry,
        ctx: &PluginContext,
        cmd: &str,
        args: &str,
    ) -> anyhow::Result<String> {
        if let Some(id) = reg.find_plugin_for_command(cmd).await {
            if let Some(e) = reg.get(&id).await {
                if !e.enabled {
                    return Err(anyhow::anyhow!("plugin disabled: {}", id));
                }
                return e.plugin.execute(cmd, args, ctx).await;
            }
        }
        Err(anyhow::anyhow!("no plugin handles command: {}", cmd))
    }

    pub async fn dispatch_tool(
        reg: &PluginRegistry,
        ctx: &PluginContext,
        plugin_id: &str,
        tool: &str,
        args: &str,
    ) -> anyhow::Result<String> {
        if let Some(e) = reg.get(plugin_id).await {
            if !e.enabled {
                return Err(anyhow::anyhow!("plugin disabled: {}", plugin_id));
            }
            // MCP tools are invoked through the manager; native tools via execute
            return e.plugin.execute(tool, args, ctx).await;
        }
        Err(anyhow::anyhow!("plugin not found: {}", plugin_id))
    }
}
