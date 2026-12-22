use crate::modules::mcp::client::McpClient;
use crate::modules::mcp::transport::{HttpTransport, StdioTransport, Transport};
use crate::plugin_manager::ToolSpec;
use serde_json::json;
use std::sync::Arc;

pub struct McpServerState {
    pub name: String,
    pub client: McpClient,
    pub tools: Vec<serde_json::Value>,
    pub resources: Vec<serde_json::Value>,
    pub prompts: Vec<serde_json::Value>,
}

pub struct McpManager {
    pub servers: Vec<McpServerState>,
}

impl McpManager {
    pub fn new() -> Self { Self { servers: Vec::new() } }

    pub fn list_servers(&self) -> String {
        self.servers.iter().map(|s| s.name.clone()).collect::<Vec<_>>().join(", ")
    }

    pub async fn connect(&mut self, transport: &str, target: &str) -> anyhow::Result<String> {
        let t: Arc<dyn Transport + Send + Sync> = match transport {
            "stdio" => {
                // target may be "cmd arg1 arg2"
                let parts: Vec<&str> = target.split_whitespace().collect();
                let mut st = StdioTransport::new(parts.first().copied().unwrap_or(""));
                st.args = parts.iter().skip(1).map(|s| s.to_string()).collect();
                Arc::new(st)
            }
            "http" => Arc::new(HttpTransport { url: target.to_string() }),
            _ => return Err(anyhow::anyhow!("unknown transport")),
        };
        let client = McpClient::new(t);
        client.initialize().await?;
        let _ = client.initialized().await;
        let tools = client.list_tools().await.unwrap_or_default();
        let resources = client.list_resources().await.unwrap_or_default();
        let prompts = client.list_prompts().await.unwrap_or_default();
        let name = format!("server{}", self.servers.len());
        self.servers.push(McpServerState { name: name.clone(), client, tools, resources, prompts });
        Ok(format!("connected {} ({} tools)", name, self.servers.last().unwrap().tools.len()))
    }

    pub fn discovered_tools(&self) -> Vec<ToolSpec> {
        let mut out = Vec::new();
        for s in &self.servers {
            for t in &s.tools {
                let name = t.get("name").and_then(|x| x.as_str()).unwrap_or("tool").to_string();
                let desc = t.get("description").and_then(|x| x.as_str()).unwrap_or("").to_string();
                let schema = t.get("inputSchema").cloned().unwrap_or(json!({"type":"object","properties":{}}));
                out.push(ToolSpec {
                    name: format!("mcp_{}_{}", s.name, name),
                    description: desc,
                    parameters: schema,
                    sensitive: true,
                });
            }
        }
        out
    }

    pub async fn call_tool_by_full_name(&mut self, full: &str, args: &str) -> anyhow::Result<String> {
        let args_v: serde_json::Value = serde_json::from_str(args).unwrap_or(json!({}));
        for s in &mut self.servers {
            for t in &s.tools {
                let name = t.get("name").and_then(|x| x.as_str()).unwrap_or("");
                let fulln = format!("mcp_{}_{}", s.name, name);
                if fulln == full {
                    let r = s.client.call_tool(name, args_v).await?;
                    return Ok(r.to_string());
                }
            }
        }
        Err(anyhow::anyhow!("tool not found: {}", full))
    }

    pub fn list_resources(&self) -> String {
        self.servers.iter().flat_map(|s| s.resources.iter()).map(|r| r.get("uri").and_then(|x| x.as_str()).unwrap_or("?").to_string()).collect::<Vec<_>>().join(", ")
    }

    pub fn list_prompts(&self) -> String {
        self.servers.iter().flat_map(|s| s.prompts.iter()).map(|p| p.get("name").and_then(|x| x.as_str()).unwrap_or("?").to_string()).collect::<Vec<_>>().join(", ")
    }

    pub async fn call_tool(&mut self, tool: &str, args: &str) -> anyhow::Result<String> {
        // find server containing tool (by suffix)
        let args_v: serde_json::Value = serde_json::from_str(args).unwrap_or(json!({}));
        for s in &mut self.servers {
            for t in &s.tools {
                let name = t.get("name").and_then(|x| x.as_str()).unwrap_or("");
                let full = format!("mcp_{}_{}", s.name, name);
                if full == tool || name == tool {
                    let r = s.client.call_tool(name, args_v).await?;
                    return Ok(r.to_string());
                }
            }
        }
        Err(anyhow::anyhow!("tool not found: {}", tool))
    }
}

impl Default for McpManager { fn default() -> Self { Self::new() } }
