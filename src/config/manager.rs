use crate::config::loader::AppConfig;

pub struct ConfigManager {
    pub config: AppConfig,
}

impl ConfigManager {
    pub fn new() -> Self {
        Self { config: crate::config::loader::load_config() }
    }
}
impl Default for ConfigManager {
    fn default() -> Self { Self::new() }
}
