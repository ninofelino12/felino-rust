#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApprovalDecision {
    Approved,
    Denied,
    Pending,
}

#[derive(Clone, Debug)]
pub struct ApprovalRequest {
    pub tool: String,
    pub args: String,
    pub reason: String,
}

#[cfg(test)]
#[path = "approval_tests.rs"]
mod tests;

pub struct ApprovalPolicy;

impl ApprovalPolicy {
    pub fn requires_approval(tool: &str, sensitive: bool) -> bool {
        sensitive
            || tool.contains("delete")
            || tool.contains("remove")
            || tool.contains("drop")
            || tool.contains("exec")
            || tool.contains("write")
            || tool.contains("update")
    }

    pub fn reason(tool: &str, sensitive: bool) -> String {
        if sensitive {
            format!("tool '{}' is marked sensitive", tool)
        } else {
            format!("tool '{}' may modify or delete data", tool)
        }
    }
}
