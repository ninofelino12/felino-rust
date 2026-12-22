use serde_json::Value;

#[derive(Clone)]
pub struct ProviderConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

impl ProviderConfig {
    pub fn from_env() -> Self {
        let api_key = std::env::var("FELINO_AI_API_KEY")
            .or_else(|_| std::env::var("OPENROUTER_API_KEY"))
            .or_else(|_| std::env::var("OPENAI_API_KEY"))
            .unwrap_or_default();
        let base_url = std::env::var("FELINO_AI_BASE_URL")
            .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());
        let model = std::env::var("FELINO_AI_MODEL")
            .unwrap_or_else(|_| "openai/gpt-4o-mini".to_string());
        Self { base_url, api_key, model }
    }
}

pub struct Provider {
    pub config: ProviderConfig,
    client: reqwest::Client,
}

impl Provider {
    pub async fn list_models(base_url: &str, api_key: &str) -> anyhow::Result<Vec<String>> {
        let url = format!("{}/models", base_url.trim_end_matches('/'));
        let client = reqwest::Client::new();
        let resp = client.get(&url).bearer_auth(api_key).send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(anyhow::anyhow!("provider error {}: {}", status, text));
        }
        let json: serde_json::Value = serde_json::from_str(&text)?;
        let mut out = Vec::new();
        if let Some(arr) = json.get("data").and_then(|x| x.as_array()) {
            for m in arr {
                if let Some(id) = m.get("id").and_then(|x| x.as_str()) {
                    out.push(id.to_string());
                }
            }
        }
        Ok(out)
    }

    pub fn new(config: ProviderConfig) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
        }
    }

    pub fn free_models(models: &[String]) -> Vec<String> {
        models.iter().filter(|m| m.contains(":free") || m.contains("free")).cloned().collect()
    }

    pub async fn chat(&self, messages: Value, tools: Value) -> anyhow::Result<Value> {
        let url = format!("{}/chat/completions", self.config.base_url.trim_end_matches('/'));
        let body = serde_json::json!({
            "model": self.config.model,
            "messages": messages,
            "tools": tools,
            "tool_choice": "auto",
        });
        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.config.api_key)
            .json(&body)
            .send()
            .await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(anyhow::anyhow!("provider error {}: {}", status, text));
        }
        let json: Value = serde_json::from_str(&text)?;
        Ok(json)
    }
}
