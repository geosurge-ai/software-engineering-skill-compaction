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

pub(super) struct Assignment(std::collections::BTreeSet<CaseId>);

impl Assignment {
    pub(super) fn parse(text: &std::ffi::OsStr) -> Result<Self, String> {
        let mut tasks = std::collections::BTreeSet::new();
        for token in text
            .to_str()
            .ok_or("The task list must use ASCII IDs.")?
            .split(',')
        {
            if tasks.len() >= MAX_CASES {
                return Err(format!("Plan too large. Supply at most {MAX_CASES} tasks."));
            }
            if !tasks.insert(CaseId::try_from(token)?) {
                return Err("The task list repeats an ID. Check the original assignment.".into());
            }
        }
        Ok(Self(tasks))
    }
    pub(super) fn finish<'a>(
        mut self,
        observed: impl Iterator<Item = &'a CaseId>,
    ) -> Result<(), String> {
        for key in observed {
            if !self.0.remove(key) {
                return Err("A task is duplicated or outside the task list. Check the assignment before calculating.".into());
            }
        }
        if !self.0.is_empty() {
            return Err(format!(
                "The task list has {} missing records. Reconcile all observations before calculating.",
                self.0.len()
            ));
        }
        Ok(())
    }
}
