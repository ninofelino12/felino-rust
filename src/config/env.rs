pub fn load_dotenv() {
    // Load project .env first, then user config .env.
    let _ = dotenvy::dotenv();
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let path = std::path::PathBuf::from(home).join(".config/felino/.env");
    let _ = dotenvy::from_path(&path);
}
