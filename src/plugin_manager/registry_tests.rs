#[cfg(test)]
mod tests {
    use crate::plugin_manager::registry::PluginRegistry;
    use super::*;
    use crate::plugin_manager::{Plugin, PluginContext, ToolSpec};
    use async_trait::async_trait;

    struct Dummy;
    #[async_trait]
    impl Plugin for Dummy {
        fn id(&self) -> &str { "dummy" }
        fn name(&self) -> &str { "Dummy" }
        fn version(&self) -> &str { "0.1.0" }
        fn description(&self) -> &str { "d" }
        fn commands(&self) -> Vec<String> { vec!["/dummy".to_string()] }
        fn capabilities(&self) -> Vec<String> { vec![] }
        fn tools(&self) -> Vec<ToolSpec> { vec![] }
        async fn initialize(&mut self, _ctx: &PluginContext) -> anyhow::Result<()> { Ok(()) }
        async fn execute(&self, _command: &str, _args: &str, _ctx: &PluginContext) -> anyhow::Result<String> { Ok("ok".into()) }
        async fn shutdown(&mut self) -> anyhow::Result<()> { Ok(()) }
    }

    #[tokio::test]
    async fn register_and_enable() {
        let reg = PluginRegistry::new();
        reg.register(std::sync::Arc::new(Dummy)).await;
        assert!(reg.get("dummy").await.is_some());
        reg.mark_configured("dummy", true).await.unwrap();
        reg.mark_validated("dummy", true).await.unwrap();
        reg.enable("dummy").await.unwrap();
        assert!(reg.get("dummy").await.unwrap().enabled);
    }

    #[tokio::test]
    async fn enable_requires_validation() {
        let reg = PluginRegistry::new();
        reg.register(std::sync::Arc::new(Dummy)).await;
        assert!(reg.enable("dummy").await.is_err());
    }

    #[tokio::test]
    async fn remove() {
        let reg = PluginRegistry::new();
        reg.register(std::sync::Arc::new(Dummy)).await;
        reg.remove("dummy").await.unwrap();
        assert!(reg.get("dummy").await.is_none());
    }
}
