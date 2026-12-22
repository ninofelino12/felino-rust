use crate::core::context::ContextManager;
use crate::core::orchestrator::Orchestrator;
use crate::core::provider::{Provider, ProviderConfig};
use crate::core::tool_registry::ToolRegistry;
use crate::plugin_manager::{PluginContext, PluginRegistry};
use std::sync::Arc;

pub struct AiCore {
    pub orchestrator: Option<Orchestrator>,
}

impl AiCore {
    pub fn new() -> Self {
        Self { orchestrator: None }
    }

    pub fn configure(
        &mut self,
        provider: ProviderConfig,
        plugins: Arc<PluginRegistry>,
        plugin_ctx: PluginContext,
        tools: ToolRegistry,
        system_prompt: &str,
    ) {
        let provider = Provider::new(provider);
        let context = ContextManager::new(system_prompt);
        self.orchestrator = Some(Orchestrator {
            provider,
            context,
            tools,
            plugins,
            plugin_ctx,
            approval_request: std::sync::Arc::new(tokio::sync::Mutex::new(None)),
            approval_sender: std::sync::Arc::new(tokio::sync::Mutex::new(None)),
            tool_status: std::sync::Arc::new(tokio::sync::Mutex::new(None)),
        });
    }

    pub async fn run_turn(&mut self, input: &str) -> anyhow::Result<String> {
        match &mut self.orchestrator {
            Some(o) => o.run_turn(input).await,
            None => Err(anyhow::anyhow!("AI not configured")),
        }
    }

    pub fn clear_context(&mut self) {
        if let Some(o) = &mut self.orchestrator {
            o.context.clear();
        }
    }
}

impl Default for AiCore {
    fn default() -> Self { Self::new() }
}
