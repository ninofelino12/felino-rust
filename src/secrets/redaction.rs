pub fn redact(s: &str) -> String {
    if s.len() <= 4 { "****".to_string() } else {
        format!("{}****", &s[..2])
    }
}
