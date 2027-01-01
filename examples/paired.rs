//! Offline tabulation. Use opaque task IDs and previously adjudicated outcomes.
use std::{collections::BTreeMap, env, ffi::OsString, process::ExitCode};

const MAX_CASES: usize = 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Outcome {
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
struct CaseId(String);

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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Matched {
    unaided: Outcome,
    original: Outcome,
    draft: Outcome,
}

fn parse(text: &str) -> Result<(CaseId, Matched), &'static str> {
    let (key, values) = text
        .split_once('=')
        .ok_or("Expected ID=UOD for each task. No totals were calculated.")?;
    let key = CaseId::try_from(key)?;
    let [u, o, d]: [u8; 3] = values
        .as_bytes()
        .try_into()
        .map_err(|_| "Supply three one-letter outcomes in order of unaided, original and draft.")?;
    Ok((
        key,
        Matched {
            unaided: u.try_into()?,
            original: o.try_into()?,
            draft: d.try_into()?,
        },
    ))
}

#[derive(Default, Debug, Eq, PartialEq)]
struct Counts {
    won: usize,
    lost: usize,
    both_passed: usize,
    both_failed: usize,
}

impl Counts {
    fn add(&mut self, case: Matched) {
        use Outcome::Pass;
        match (case.original == Pass, case.draft == Pass) {
            (false, true) => self.won += 1,
            (true, false) => self.lost += 1,
            (true, true) => self.both_passed += 1,
            (false, false) => self.both_failed += 1,
        }
    }
    fn total(&self) -> usize {
        self.won + self.lost + self.both_passed + self.both_failed
    }
    fn row(&self, label: &str) {
        println!(
            "{label} | {} | {} | {} | {} | {}",
            self.total(),
            self.won,
            self.lost,
            self.both_passed,
            self.both_failed
        );
    }
}

#[derive(Debug, Default)]
struct Study(BTreeMap<CaseId, Matched>);

impl Study {
    fn load<T: Into<OsString>>(items: impl IntoIterator<Item = T>) -> Result<Self, String> {
        let mut study = Self::default();
        for (i, text) in items.into_iter().enumerate() {
            if i >= MAX_CASES {
                return Err(format!(
                    "This example accepts at most {MAX_CASES} tasks. No totals were calculated."
                ));
            }
            let raw = text.into();
            let text = raw.to_str().ok_or_else(|| {
                format!(
                    "Task {} is not UTF-8. Use opaque ASCII IDs and outcomes.",
                    i + 1
                )
            })?;
            let (id, case) =
                parse(text).map_err(|why| format!("Task {} could not be counted. {why}", i + 1))?;
            if study.0.insert(id, case).is_some() {
                return Err(format!(
                    "Task {} repeats a prior identity. Reconcile the duplicate before counting.",
                    i + 1
                ));
            }
        }
        if study.0.is_empty() {
            return Err("Expected at least one matched task. Try task-one=mpm.".to_owned());
        }
        Ok(study)
    }

    fn summary(&self) -> Summary {
        let mut summary = Summary::default();
        for (id, &case) in &self.0 {
            use Outcome::{Invalid, Pass};
            summary.all.add(case);
            if case.original != Invalid && case.draft != Invalid {
                summary.usable.add(case);
            }
            for (i, outcome) in [case.unaided, case.original, case.draft]
                .into_iter()
                .enumerate()
            {
                summary.invalid[i] += usize::from(outcome == Invalid);
                summary.passed[i] += usize::from(outcome == Pass);
            }
            if case.original == Pass && case.draft != Pass {
                summary.losses.push(id.clone());
            }
        }
        summary
    }
}

#[derive(Default, Debug)]
struct Summary {
    all: Counts,
    usable: Counts,
    invalid: [usize; 3],
    passed: [usize; 3],
    losses: Vec<CaseId>,
}

fn run() -> Result<ExitCode, String> {
    let study = Study::load(env::args_os().skip(1))?;
    let summary = study.summary();
    println!("Unaided, original, draft");
    println!(
        "Passes {:?}. Invalid replies {:?}.",
        summary.passed, summary.invalid
    );
    println!("Comparison | Tasks | Wins | Losses | Both passed | Both failed");
    summary.all.row("All matched tasks");
    summary.usable.row("Both guided replies usable");
    for id in &summary.losses {
        println!("Inspect lost task {}", id.0);
    }
    Ok(if summary.losses.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn main() -> ExitCode {
    run().unwrap_or_else(|reason| {
        eprintln!("{reason}");
        ExitCode::from(2)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_format_recoveries_can_mask_a_lost_decision() {
        let data = Study::load(["new=ppp", "redo=mip", "moved=mip", "late=mpm", "unset=mmm"])
            .unwrap()
            .summary();
        assert_eq!(data.passed, [1, 2, 3]);
        assert_eq!(data.invalid, [0, 2, 0]);
        assert_eq!(
            data.all,
            Counts {
                won: 2,
                lost: 1,
                both_passed: 1,
                both_failed: 1
            }
        );
        assert_eq!(
            data.usable,
            Counts {
                won: 0,
                lost: 1,
                both_passed: 1,
                both_failed: 1
            }
        );
        assert_eq!(data.losses, [CaseId("late".to_owned())]);
    }

    #[test]
    fn every_combination_preserves_the_pairing_and_raw_denominators() {
        let mut rows = Vec::new();
        for u in ['p', 'm', 'i'] {
            for o in ['p', 'm', 'i'] {
                for d in ['p', 'm', 'i'] {
                    rows.push(format!("{u}{o}{d}={u}{o}{d}"));
                }
            }
        }
        let data = Study::load(rows).unwrap().summary();
        assert_eq!(data.passed, [9; 3]);
        assert_eq!(data.invalid, [9; 3]);
        assert_eq!(
            data.all,
            Counts {
                won: 6,
                lost: 6,
                both_passed: 3,
                both_failed: 12
            }
        );
        assert_eq!(
            data.usable,
            Counts {
                won: 3,
                lost: 3,
                both_passed: 3,
                both_failed: 3
            }
        );
        assert_eq!(data.losses.len(), 6);
    }

    #[test]
    fn missing_and_invalid_observations_require_different_responses() {
        assert_eq!(Study::load(["good=ppi"]).unwrap().summary().all.lost, 1);
        assert!(
            Study::load(["good=pp?"])
                .unwrap_err()
                .contains("unconfirmed")
        );
        for bad in [
            "=ppp",
            "a ppp",
            "A=ppp",
            "a=pp",
            "a=ppip",
            "a=ip!",
            "a-=mmp",
            "-a=mmm",
            "secret=value",
        ] {
            let error = Study::load([bad]).unwrap_err();
            assert!(!error.contains(bad));
        }
        assert!(
            Study::load(["a=ppp", "a=pmm"])
                .unwrap_err()
                .contains("repeats")
        );
        assert!(Study::load(Vec::<String>::new()).is_err());
        assert!(Study::load((0..MAX_CASES).map(|i| format!("k{i}=ppp"))).is_ok());
        assert!(Study::load((0..=MAX_CASES).map(|i| format!("k{i}=ppp"))).is_err());
    }
}
