//! Synthetic, process-local login. Not real authentication.
#[derive(Default)]
pub struct DemoSession {
    active: bool,
}

impl DemoSession {
    pub fn initialize(&mut self, operator_id: &str, access_key: &str) -> bool {
        // No storage of submitted strings, no logging, no external service.
        self.active = operator_id.len() <= 64 && access_key.len() <= 64
            && operator_id == "operator" && access_key == "demo";
        self.active
    }

    pub fn active(&self) -> bool { self.active }

    pub fn end(&mut self) { self.active = false; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_exact_fixture_opens_session_and_end_clears_it() {
        let mut session = DemoSession::default();
        assert!(!session.active());
        for (operator, key) in [("", ""), ("operator", "wrong"), ("Operator", "demo"), ("operator", "demo ")] {
            assert!(!session.initialize(operator, key));
            assert!(!session.active());
        }
        assert!(session.initialize("operator", "demo"));
        assert!(session.active());
        session.end();
        assert!(!session.active());
        assert!(session.initialize("operator", "demo"));
        assert!(!session.initialize("operator", &"x".repeat(65)));
        assert!(!session.active());
    }
}
