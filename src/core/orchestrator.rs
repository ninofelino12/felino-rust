use crate::core::context::ContextManager;
use crate::core::provider::Provider;
use crate::core::tool_registry::ToolRegistry;
use crate::plugin_manager::PluginContext;
use serde_json::Value;

pub struct Orchestrator {
    pub provider: Provider,
    pub context: ContextManager,
    pub tools: ToolRegistry,
    pub plugins: std::sync::Arc<crate::plugin_manager::registry::PluginRegistry>,
    pub plugin_ctx: PluginContext,
    pub approval_request: std::sync::Arc<tokio::sync::Mutex<Option<crate::core::approval::ApprovalRequest>>>,
    pub approval_sender: std::sync::Arc<tokio::sync::Mutex<Option<tokio::sync::oneshot::Sender<bool>>>>,
    pub tool_status: std::sync::Arc<tokio::sync::Mutex<Option<String>>>,
}

impl Orchestrator {
    pub async fn run_turn(&mut self, user_input: &str) -> anyhow::Result<String> {
        self.context.add_user(user_input);
        *self.tool_status.lock().await = None;
        let mut final_text = String::new();

        for _ in 0..8 {
            let msgs = self.context.to_openai();
            let tools = serde_json::json!(self.tools.to_openai_tools());
            let resp = self.provider.chat(msgs, tools).await?;
            let choice = resp["choices"][0].clone();
            let msg = choice["message"].clone();
            let content = msg["content"].as_str().map(|s| s.to_string());
            let tool_calls = msg["tool_calls"].clone();

            let has_tools = tool_calls.is_array() && !tool_calls.as_array().unwrap().is_empty();

            if has_tools {
                self.context.add_assistant(content.clone(), Some(tool_calls.clone()));
                for tc in tool_calls.as_array().unwrap() {
                    let id = tc["id"].as_str().unwrap_or("").to_string();
                    let name = tc["function"]["name"].as_str().unwrap_or("").to_string();
                    let args_str = tc["function"]["arguments"].as_str().unwrap_or("{}");
                    let args: Value = serde_json::from_str(args_str).unwrap_or(Value::Null);

                    *self.tool_status.lock().await = Some(name.clone());

                    // find plugin
                    let entry = self.tools.get(&name);
                    let result = if let Some(e) = entry {
                        let sensitive = e.spec.sensitive;
                        if crate::core::approval::ApprovalPolicy::requires_approval(&name, sensitive) {
                            let req = crate::core::approval::ApprovalRequest {
                                tool: name.clone(),
                                args: args.to_string(),
                                reason: crate::core::approval::ApprovalPolicy::reason(&name, sensitive),
                            };
                            // Store pending request and wait for decision
                            *self.approval_request.lock().await = Some(req.clone());
                            let (tx, rx) = tokio::sync::oneshot::channel::<bool>();
                            *self.approval_sender.lock().await = Some(tx);
                            let approved = rx.await.unwrap_or(false);
                            *self.approval_request.lock().await = None;
                            *self.approval_sender.lock().await = None;
                            if !approved {
                                *self.tool_status.lock().await = None;
                                self.context.add_tool_result(&id, "denied by user");
                                continue;
                            }
                        }
                        let args_s = args.to_string();
                        match crate::plugin_manager::dispatcher::Dispatcher::dispatch_tool(
                            &self.plugins,
                            &self.plugin_ctx,
                            &e.plugin_id,
                            &name,
                            &args_s,
                        )
                        .await
                        {
                            Ok(r) => r,
                            Err(err) => format!("error: {}", err),
                        }
                    } else {
                        format!("unknown tool: {}", name)
                    };
                    *self.tool_status.lock().await = None;
                    self.context.add_tool_result(&id, &result);
                }
                continue;
            } else {
                *self.tool_status.lock().await = None;
                let text = content.unwrap_or_default();
                self.context.add_assistant(Some(text.clone()), None);
                final_text = text;
                break;
            }
        }
        Ok(final_text)
    }
}
