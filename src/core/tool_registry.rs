use crate::plugin_manager::{PluginRegistry, ToolSpec};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct ToolEntry {
    pub plugin_id: String,
    pub spec: ToolSpec,
}

pub struct ToolRegistry {
    tools: std::sync::Mutex<HashMap<String, ToolEntry>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: std::sync::Mutex::new(HashMap::new()),
        }
    }

    pub fn register(&self, plugin_id: &str, spec: ToolSpec) {
        let mut map = self.tools.lock().unwrap();
        map.insert(spec.name.clone(), ToolEntry {
            plugin_id: plugin_id.to_string(),
            spec,
        });
    }

    pub fn list(&self) -> Vec<ToolEntry> {
        let map = self.tools.lock().unwrap();
        map.values().cloned().collect()
    }

    pub fn get(&self, name: &str) -> Option<ToolEntry> {
        let map = self.tools.lock().unwrap();
        map.get(name).cloned()
    }

    pub async fn refresh_from_plugins(&self, reg: &PluginRegistry) {
        let all = reg.all_tools().await;
        let mut map = self.tools.lock().unwrap();
        map.clear();
        for (pid, spec) in all {
            map.insert(spec.name.clone(), ToolEntry {
                plugin_id: pid,
                spec,
            });
        }
    }

    pub fn to_openai_tools(&self) -> Vec<Value> {
        let map = self.tools.lock().unwrap();
        map.values()
            .map(|e| {
                serde_json::json!({
                    "type": "function",
                    "function": {
                        "name": e.spec.name,
                        "description": e.spec.description,
                        "parameters": e.spec.parameters,
                    }
                })
            })
            .collect()
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}
