#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;

use super::{Plugin, PluginContext, ToolSpec};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct PluginEntry {
    pub plugin: Arc<dyn Plugin>,
    pub enabled: bool,
    pub installed: bool,
    pub configured: bool,
    pub validated: bool,
}

pub struct PluginRegistry {
    plugins: RwLock<HashMap<String, PluginEntry>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            plugins: RwLock::new(HashMap::new()),
        }
    }

    pub async fn register(&self, plugin: Arc<dyn Plugin>) {
        let id = plugin.id().to_string();
        let mut map = self.plugins.write().await;
        map.insert(id, PluginEntry { plugin, enabled: false, installed: true, configured: false, validated: false });
    }

    pub async fn enable(&self, id: &str) -> anyhow::Result<()> {
        let mut map = self.plugins.write().await;
        if let Some(e) = map.get_mut(id) {
            if !e.validated {
                return Err(anyhow::anyhow!("plugin not validated: {}", id));
            }
            e.enabled = true;
            Ok(())
        } else {
            Err(anyhow::anyhow!("plugin not found: {}", id))
        }
    }

    pub async fn mark_configured(&self, id: &str, v: bool) -> anyhow::Result<()> {
        let mut map = self.plugins.write().await;
        if let Some(e) = map.get_mut(id) {
            e.configured = v;
            Ok(())
        } else {
            Err(anyhow::anyhow!("plugin not found: {}", id))
        }
    }

    pub async fn mark_validated(&self, id: &str, v: bool) -> anyhow::Result<()> {
        let mut map = self.plugins.write().await;
        if let Some(e) = map.get_mut(id) {
            e.validated = v;
            Ok(())
        } else {
            Err(anyhow::anyhow!("plugin not found: {}", id))
        }
    }

    pub async fn remove(&self, id: &str) -> anyhow::Result<()> {
        let mut map = self.plugins.write().await;
        map.remove(id);
        Ok(())
    }

    pub async fn disable(&self, id: &str) -> anyhow::Result<()> {
        let mut map = self.plugins.write().await;
        if let Some(e) = map.get_mut(id) {
            e.enabled = false;
            Ok(())
        } else {
            Err(anyhow::anyhow!("plugin not found: {}", id))
        }
    }

    pub async fn get(&self, id: &str) -> Option<PluginEntry> {
        let map = self.plugins.read().await;
        map.get(id).cloned()
    }

    pub async fn list(&self) -> Vec<PluginEntry> {
        let map = self.plugins.read().await;
        map.values().cloned().collect()
    }

    pub async fn all_tools(&self) -> Vec<(String, ToolSpec)> {
        let map = self.plugins.read().await;
        let mut out = Vec::new();
        for (id, e) in map.iter() {
            if !e.enabled {
                continue;
            }
            for t in e.plugin.tools() {
                out.push((id.clone(), t));
            }
        }
        out
    }

    pub async fn find_plugin_for_command(&self, cmd: &str) -> Option<String> {
        let map = self.plugins.read().await;
        for (id, e) in map.iter() {
            if !e.enabled {
                continue;
            }
            if e.plugin.commands().iter().any(|c| c == cmd) {
                return Some(id.clone());
            }
        }
        None
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

pub async fn init_plugins(reg: &PluginRegistry, ctx: &PluginContext) -> anyhow::Result<()> {
    // initialize all registered plugins
    let entries = reg.list().await;
    for e in entries {
        let p = e.plugin.clone();
        // Plugin trait object not mutable easily; skip deep init for now
        let _ = ctx;
        let _ = p;
    }
    Ok(())
}
