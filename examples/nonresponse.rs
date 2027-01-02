//! Bounds for an exhausted study. Never fill in a missing result.
mod judged;
use judged::{Assignment, CaseId, MAX_CASES, Outcome};
use std::{collections::BTreeMap, env, ffi::OsString, process::ExitCode};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Receipt {
    Observed(Outcome),
    Unobserved,
}

impl TryFrom<u8> for Receipt {
    type Error = &'static str;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        if value == b'?' {
            Ok(Self::Unobserved)
        } else {
            Outcome::try_from(value).map(Self::Observed)
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Task {
    unaided: Receipt,
    original: Receipt,
    draft: Receipt,
}

impl Task {
    fn parse(record: &str) -> Result<(CaseId, Self), &'static str> {
        let (key, fields) = record
            .split_once('=')
            .ok_or("Expected ID=UOD for each task.")?;
        let [u, o, d]: [u8; 3] = fields.as_bytes().try_into().map_err(
            |_| "Supply one outcome each for the unaided, original and draft conditions.",
        )?;
        Ok((
            CaseId::try_from(key)?,
            Self {
                unaided: u.try_into()?,
                original: o.try_into()?,
                draft: d.try_into()?,
            },
        ))
    }
    fn has_gap(self) -> bool {
        [self.unaided, self.original, self.draft].contains(&Receipt::Unobserved)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Bounds {
    certain: usize,
    possible: usize,
}

impl Bounds {
    fn count<const N: usize>(&mut self, requirements: [(Receipt, bool); N]) {
        let mut complete = true;
        for (receipt, pass) in requirements {
            match receipt {
                Receipt::Observed(o) if (o == Outcome::Pass) != pass => return,
                Receipt::Unobserved => complete = false,
                Receipt::Observed(_) => {}
            }
        }
        self.certain += usize::from(complete);
        self.possible += 1;
    }
}

fn bounds(tasks: impl Iterator<Item = Task>) -> [Bounds; 3] {
    let [mut gains, mut losses, mut lost_help] = [Bounds::default(); 3];
    for task in tasks {
        gains.count([(task.original, false), (task.draft, true)]);
        let loss = [(task.original, true), (task.draft, false)];
        losses.count(loss);
        lost_help.count([(task.unaided, false), loss[0], loss[1]]);
    }
    [gains, losses, lost_help]
}

struct Panel(BTreeMap<CaseId, Task>);

impl Panel {
    fn load<T: Into<OsString>>(args: impl IntoIterator<Item = T>) -> Result<Self, String> {
        let mut args = args.into_iter().map(Into::into);
        let usage = "The original task list is required. Start with --expect id1,id2 and include every record.";
        if args.next().as_deref() != Some("--expect".as_ref()) {
            return Err(usage.into());
        }
        let plan = Assignment::parse(&args.next().ok_or(usage)?)?;
        let mut tasks = BTreeMap::new();
        for (i, arg) in args.enumerate() {
            if i >= MAX_CASES {
                return Err(format!(
                    "More than {MAX_CASES} tasks supplied. Check the original list."
                ));
            }
            let text = arg.to_str().ok_or("Use ASCII IDs and outcomes.")?;
            let (id, task) = Task::parse(text)
                .map_err(|reason| format!("Task {} could not be counted. {reason}", i + 1))?;
            if tasks.insert(id, task).is_some() {
                return Err(format!(
                    "Task {} repeats a prior ID. Reconcile the duplicate before counting.",
                    i + 1
                ));
            }
        }
        plan.finish(tasks.keys())?;
        Ok(Self(tasks))
    }

    fn print(&self) -> ExitCode {
        let [gains, losses, lost_help] = bounds(self.0.values().copied());
        println!("Tasks | {}", self.0.len());
        println!("Change | Minimum | Maximum");
        for (name, b) in [
            ("Gains", gains),
            ("Losses", losses),
            ("Losses where unaided also failed", lost_help),
        ] {
            println!("{name} | {} | {}", b.certain, b.possible);
        }
        let mut gap = false;
        for (id, t) in &self.0 {
            if t.has_gap() {
                println!("Unobserved outcome on {}", id.label());
                gap = true;
            }
        }
        if gap {
            eprintln!(
                "The panel is incomplete. Keep the gaps open in the report. These separate ranges cannot qualify an edit."
            );
            ExitCode::from(2)
        } else if losses.certain != 0 {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        }
    }
}

fn main() -> ExitCode {
    match Panel::load(env::args_os().skip(1)) {
        Ok(panel) => panel.print(),
        Err(reason) => {
            eprintln!("No ranges calculated. {reason}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_plan_is_required_and_records_cannot_disappear() {
        for args in [
            vec!["x=???"],
            vec!["--expect", "x,y", "x=???"],
            vec!["--expect", "x", "y=ppp"],
            vec!["--expect", "x", "x=ppp", "x=???"],
            vec!["--expect", "x", "x=pp"],
            vec!["--expect", "x", "x=p-p"],
        ] {
            assert!(Panel::load(args).is_err());
        }
    }

    #[test]
    fn a_missing_control_does_not_hide_an_observed_loss() {
        let panel = Panel::load(["--expect", "a,b", "b=mp?", "a=?pi"]).unwrap();
        assert_eq!(
            bounds(panel.0.values().copied()),
            [
                Bounds::default(),
                Bounds {
                    certain: 1,
                    possible: 2
                },
                Bounds {
                    certain: 0,
                    possible: 2
                },
            ]
        );
        assert_eq!(panel.print(), ExitCode::from(2));
    }

    #[test]
    fn unusable_is_observed() {
        let panel = Panel::load(["--expect", "a", "a=ipi"]).unwrap();
        assert_eq!(panel.print(), ExitCode::FAILURE);
        let panel = Panel::load(["--expect", "a", "a=ipp"]).unwrap();
        assert_eq!(panel.print(), ExitCode::SUCCESS);
    }

    #[test]
    fn every_endpoint_is_attained_over_two_tasks() {
        for word in 0..4096 {
            let input: [u8; 6] = std::array::from_fn(|i| b"pmi?"[(word >> (2 * i)) & 3usize]);
            let rows = std::str::from_utf8(&input).unwrap();
            let a = Task::parse(&format!("a={}", &rows[..3])).unwrap().1;
            let b = Task::parse(&format!("b={}", &rows[3..])).unwrap().1;
            let answer = bounds([a, b].into_iter());
            let mut found = [Bounds {
                certain: 3,
                possible: 0,
            }; 3];
            for bits in 0..64 {
                let pass: [bool; 6] = std::array::from_fn(|i| bits & (1 << i) != 0);
                if (0..6).any(|i| input[i] != b'?' && pass[i] != (input[i] == b'p')) {
                    continue;
                }
                let mut counts = [0; 3];
                for [u, o, d] in pass.as_chunks::<3>().0 {
                    counts[0] += usize::from(!o && *d);
                    counts[1] += usize::from(*o && !d);
                    counts[2] += usize::from(!u && *o && !d);
                }
                for (range, count) in found.iter_mut().zip(counts) {
                    range.certain = range.certain.min(count);
                    range.possible = range.possible.max(count);
                }
            }
            assert_eq!(answer, found, "{rows}");
        }
    }
}
