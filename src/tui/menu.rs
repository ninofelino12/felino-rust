pub const COMMANDS: &[&str] = &[
    "/ai", "/neon", "/firestore", "/rtdb", "/shell", "/arduino", "/mcp",
    "/help", "/clear", "/exit", "/install", "/configure", "/enable", "/disable",
    "/remove",
];

#[cfg(test)]
#[path = "menu_tests.rs"]
mod tests;

pub fn filter(prefix: &str) -> Vec<&'static str> {
    let q = prefix.trim().to_lowercase();
    if q.is_empty() {
        return COMMANDS.to_vec();
    }
    COMMANDS
        .iter()
        .copied()
        .filter(|c| {
            let name = c.trim_start_matches('/').to_lowercase();
            c.to_lowercase().starts_with(&q) || name.starts_with(&q)
        })
        .collect()
}
