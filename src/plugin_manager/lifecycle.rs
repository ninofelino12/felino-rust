use super::PluginRegistry;

pub struct Lifecycle;

impl Lifecycle {
    pub async fn enable(reg: &PluginRegistry, id: &str) -> anyhow::Result<()> {
        reg.enable(id).await
    }
    pub async fn disable(reg: &PluginRegistry, id: &str) -> anyhow::Result<()> {
        reg.disable(id).await
    }
    pub async fn configure(reg: &PluginRegistry, id: &str) -> anyhow::Result<()> {
        reg.mark_configured(id, true).await
    }
    pub async fn validate(reg: &PluginRegistry, id: &str) -> anyhow::Result<()> {
        reg.mark_validated(id, true).await
    }
    pub async fn remove(reg: &PluginRegistry, id: &str) -> anyhow::Result<()> {
        reg.remove(id).await
    }
}
