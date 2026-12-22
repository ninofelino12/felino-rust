pub struct SecretManager;

impl SecretManager {
    pub fn get(&self, key: &str) -> Option<String> {
        std::env::var(key).ok()
    }
}
impl Default for SecretManager {
    fn default() -> Self { Self }
}
