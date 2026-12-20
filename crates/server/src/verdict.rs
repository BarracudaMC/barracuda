//! crates/server/src/verdict.rs
//! Common verdict enum shared by all security pillars.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Deny,
    Kick,
    Limbo,
    Shadow,
}

impl Verdict {
    pub fn is_allowed(&self) -> bool {
        matches!(self, Verdict::Allow)
    }

    pub fn is_blocked(&self) -> bool {
        matches!(self, Verdict::Deny | Verdict::Kick | Verdict::Shadow)
    }

    pub fn reason(&self) -> &'static str {
        match self {
            Verdict::Allow => "allowed",
            Verdict::Deny => "denied",
            Verdict::Kick => "kicked",
            Verdict::Limbo => "in limbo",
            Verdict::Shadow => "shadowed",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verdict_reasons() {
        assert_eq!(Verdict::Allow.reason(), "allowed");
        assert!(Verdict::Deny.is_blocked());
        assert!(Verdict::Allow.is_allowed());
    }
}
