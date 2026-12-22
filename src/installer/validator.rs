pub struct Validator;
impl Validator {
    pub fn validate_url(u: &str) -> bool { u.starts_with("http") }
}
