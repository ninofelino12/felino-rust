use serde::Deserialize;

#[derive(Deserialize, Default, Clone)]
pub struct AppConfig {
    #[serde(default)]
    pub app: AppSection,
    #[serde(default)]
    pub ai: AiSection,
    #[serde(default)]
    pub modules: std::collections::HashMap<String, bool>,
}

#[derive(Deserialize, Default, Clone)]
pub struct AppSection {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_mode")]
    pub default_mode: String,
}

fn default_theme() -> String { "dark".to_string() }
fn default_mode() -> String { "ai".to_string() }

#[derive(Deserialize, Default, Clone)]
pub struct AiSection {
    #[serde(default)]
    pub provider: String,
}

pub fn load_config() -> AppConfig {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let path = std::path::PathBuf::from(home).join(".config/felino/config.toml");
    if let Ok(s) = std::fs::read_to_string(&path) {
        toml::from_str(&s).unwrap_or_default()
    } else {
        AppConfig::default()
    }
}
