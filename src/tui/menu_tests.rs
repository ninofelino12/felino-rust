#[cfg(test)]
mod tests {
    use crate::tui::menu::{filter, COMMANDS};
    use super::*;

    #[test]
    fn filter_empty_returns_all() {
        let v = filter("");
        assert_eq!(v.len(), COMMANDS.len());
    }

    #[test]
    fn filter_prefix() {
        let v = filter("/ne");
        assert!(v.contains(&"/neon"));
        assert!(!v.contains(&"/ai"));
    }

    #[test]
    fn filter_case_insensitive() {
        let v = filter("NEON");
        assert!(v.contains(&"/neon"));
    }

    #[test]
    fn filter_without_slash() {
        let v = filter("help");
        assert!(v.contains(&"/help"));
    }
}
