#[cfg(test)]
mod tests {
    use crate::core::context::ContextManager;
    use super::*;

    #[test]
    fn add_and_to_openai() {
        let mut c = ContextManager::new("sys");
        c.add_user("hi");
        let v = c.to_openai();
        assert!(v.is_array());
        assert!(v.as_array().unwrap().len() >= 2);
    }

    #[test]
    fn trim_to() {
        let mut c = ContextManager::new("sys");
        for i in 0..10 { c.add_user(&format!("m{}", i)); }
        c.trim_to(3);
        assert!(c.messages.len() <= 3);
    }

    #[test]
    fn clear() {
        let mut c = ContextManager::new("sys");
        c.add_user("hi");
        c.clear();
        assert!(c.messages.is_empty());
    }
}
