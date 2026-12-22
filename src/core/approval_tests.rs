#[cfg(test)]
mod tests {
    use crate::core::approval::ApprovalPolicy;
    use super::*;

    #[test]
    fn sensitive_requires_approval() {
        assert!(ApprovalPolicy::requires_approval("neon_query", true));
    }

    #[test]
    fn delete_requires_approval() {
        assert!(ApprovalPolicy::requires_approval("delete_user", false));
    }

    #[test]
    fn safe_does_not() {
        assert!(!ApprovalPolicy::requires_approval("firestore_get", false));
    }

    #[test]
    fn reason_not_empty() {
        let r = ApprovalPolicy::reason("x", true);
        assert!(!r.is_empty());
    }
}
