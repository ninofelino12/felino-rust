use crate::modules::mcp::transport::Transport;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub struct McpClient {
    pub transport: Arc<dyn Transport + Send + Sync>,
    next_id: AtomicU64,
}

impl McpClient {
    pub fn new(transport: Arc<dyn Transport + Send + Sync>) -> Self {
        Self { transport, next_id: AtomicU64::new(1) }
    }

    fn next_id(&self) -> u64 { self.next_id.fetch_add(1, Ordering::SeqCst) }

    pub async fn request(&self, method: &str, params: Value) -> anyhow::Result<Value> {
        let id = self.next_id();
        let req = json!({"jsonrpc":"2.0","id":id,"method":method,"params":params});
        let resp_text = self.transport.send(&req.to_string()).await?;
        // resp may be multiple lines; take last json object
        let mut last = None;
        for line in resp_text.lines() {
            let l = line.trim();
            if l.is_empty() { continue; }
            if let Ok(v) = serde_json::from_str::<Value>(l) {
                if v.get("id").and_then(|x| x.as_u64()) == Some(id) {
                    last = Some(v);
                    break;
                }
                last = Some(v);
            }
        }
        let v = last.ok_or_else(|| anyhow::anyhow!("no response"))?;
        if let Some(err) = v.get("error") {
            return Err(anyhow::anyhow!("mcp error: {}", err));
        }
        Ok(v.get("result").cloned().unwrap_or(Value::Null))
    }

    pub async fn initialize(&self) -> anyhow::Result<Value> {
        self.request("initialize", json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": {"name":"felino","version":"0.1.0"}
        })).await
    }

    pub async fn initialized(&self) -> anyhow::Result<()> {
        // notification
        let _ = self.transport.send(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string()).await;
        Ok(())
    }

    pub async fn list_tools(&self) -> anyhow::Result<Vec<Value>> {
        let r = self.request("tools/list", json!({})).await?;
        Ok(r.get("tools").and_then(|x| x.as_array()).cloned().unwrap_or_default())
    }

    pub async fn list_resources(&self) -> anyhow::Result<Vec<Value>> {
        let r = self.request("resources/list", json!({})).await?;
        Ok(r.get("resources").and_then(|x| x.as_array()).cloned().unwrap_or_default())
    }

    pub async fn list_prompts(&self) -> anyhow::Result<Vec<Value>> {
        let r = self.request("prompts/list", json!({})).await?;
        Ok(r.get("prompts").and_then(|x| x.as_array()).cloned().unwrap_or_default())
    }

    pub async fn call_tool(&self, name: &str, args: Value) -> anyhow::Result<Value> {
        self.request("tools/call", json!({"name": name, "arguments": args})).await
    }
}
