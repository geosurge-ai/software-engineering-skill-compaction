pub(super) const MAX_CASES: usize = 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Outcome {
    Pass,
    Miss,
    Invalid,
}

impl TryFrom<u8> for Outcome {
    type Error = &'static str;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'p' => Ok(Self::Pass),
            b'm' => Ok(Self::Miss),
            b'i' => Ok(Self::Invalid),
            b'?' => Err(
                "A request is unconfirmed. Keep the reservation and resolve it before comparing.",
            ),
            _ => Err("Use p for a pass, m for a missed requirement or i for an unusable reply."),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) struct CaseId(String);

impl CaseId {
    pub(super) fn label(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for CaseId {
    type Error = &'static str;
    fn try_from(text: &str) -> Result<Self, Self::Error> {
        if !(1..=48).contains(&text.len())
            || !text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || text.starts_with('-')
            || text.ends_with('-')
        {
            return Err(
                "Each task needs a unique ID of 1–48 lowercase letters, digits or internal hyphens, beginning with a letter or digit.",
            );
        }
        Ok(Self(text.to_owned()))
    }
}
