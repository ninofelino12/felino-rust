#[cfg(test)]
#[path = "context_tests.rs"]
mod tests;

use serde_json::Value;

#[derive(Clone, Debug)]
pub struct Message {
    pub role: String,
    pub content: Option<String>,
    pub tool_calls: Option<Value>,
    pub tool_call_id: Option<String>,
}

pub struct ContextManager {
    pub messages: Vec<Message>,
    pub system_prompt: String,
}

impl ContextManager {
    pub fn new(system_prompt: &str) -> Self {
        Self {
            messages: Vec::new(),
            system_prompt: system_prompt.to_string(),
        }
    }

    pub fn add_user(&mut self, content: &str) {
        self.messages.push(Message {
            role: "user".to_string(),
            content: Some(content.to_string()),
            tool_calls: None,
            tool_call_id: None,
        });
    }

    pub fn add_assistant(&mut self, content: Option<String>, tool_calls: Option<Value>) {
        self.messages.push(Message {
            role: "assistant".to_string(),
            content,
            tool_calls,
            tool_call_id: None,
        });
    }

    pub fn add_tool_result(&mut self, tool_call_id: &str, content: &str) {
        self.messages.push(Message {
            role: "tool".to_string(),
            content: Some(content.to_string()),
            tool_calls: None,
            tool_call_id: Some(tool_call_id.to_string()),
        });
    }

    pub fn to_openai(&self) -> Value {
        let mut msgs = Vec::new();
        msgs.push(serde_json::json!({"role":"system","content":self.system_prompt}));
        for m in &self.messages {
            let mut obj = serde_json::json!({"role": m.role});
            if let Some(c) = &m.content {
                obj["content"] = serde_json::json!(c);
            } else {
                obj["content"] = serde_json::Value::Null;
            }
            if let Some(tc) = &m.tool_calls {
                obj["tool_calls"] = tc.clone();
            }
            if let Some(id) = &m.tool_call_id {
                obj["tool_call_id"] = serde_json::json!(id);
            }
            msgs.push(obj);
        }
        serde_json::json!(msgs)
    }

    pub fn clear(&mut self) {
        self.messages.clear();
    }

    pub fn trim_to(&mut self, max: usize) {
        if self.messages.len() > max {
            let excess = self.messages.len() - max;
            self.messages.drain(0..excess);
        }
    }
}
