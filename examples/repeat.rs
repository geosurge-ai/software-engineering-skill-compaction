//! Four matched observations, one predeclared task list, no model credentials.
mod judged;
use judged::{CaseId, MAX_CASES, Outcome};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    ffi::OsString,
    process::ExitCode,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Change {
    Win,
    Loss,
    Tie,
}
impl Change {
    fn between(first: Outcome, next: Outcome) -> Self {
        use Outcome::Pass;
        match (first == Pass, next == Pass) {
            (true, false) => Self::Loss,
            (false, true) => Self::Win,
            _ => Self::Tie,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Answers([Outcome; 4]);
impl TryFrom<&str> for Answers {
    type Error = &'static str;
    fn try_from(data: &str) -> Result<Self, Self::Error> {
        let [a, b, c, d]: [u8; 4] = data.as_bytes().try_into().map_err(
            |_| "Supply four outcomes in order of original, draft, original again, draft again.",
        )?;
        Ok(Self([
            a.try_into()?,
            b.try_into()?,
            c.try_into()?,
            d.try_into()?,
        ]))
    }
}
impl Answers {
    fn pairs(self) -> [(Outcome, Outcome); 4] {
        let [a, b, c, d] = self.0;
        [(a, c), (b, d), (a, b), (c, d)]
    }
    fn repeated(self) -> Option<Change> {
        let [a, b, c, d] = self.0;
        let first = Change::between(a, b);
        (first != Change::Tie && first == Change::between(c, d)).then_some(first)
    }
}

#[derive(Debug)]
struct Panel(BTreeMap<CaseId, Answers>);
impl Panel {
    fn load<T: Into<OsString>>(args: impl IntoIterator<Item = T>) -> Result<Self, String> {
        let mut args = args.into_iter().map(Into::into);
        let plan = args
            .next()
            .ok_or("Supply the frozen task IDs separated by commas, then ID=pppp for each task.")?;
        let mut pending = BTreeSet::new();
        for entry in plan
            .to_str()
            .ok_or("The task list must use ASCII IDs.")?
            .split(',')
        {
            if pending.len() >= MAX_CASES {
                return Err(format!("Plan too large. Supply at most {MAX_CASES} tasks."));
            }
            if !pending.insert(CaseId::try_from(entry)?) {
                return Err("The task list repeats an ID. Check the original assignment.".into());
            }
        }
        let mut rows = BTreeMap::new();
        for (i, arg) in args.enumerate() {
            let (id, values) = arg
                .to_str()
                .and_then(|s| s.split_once('='))
                .ok_or_else(|| {
                    format!(
                        "Record {} needs an ASCII task ID, = and four outcomes.",
                        i + 1
                    )
                })?;
            let key = CaseId::try_from(id)?;
            if !pending.remove(&key) {
                return Err(format!(
                    "Record {} is duplicated or outside the task list. Check the assignment before calculating.",
                    i + 1
                ));
            }
            let answers = Answers::try_from(values)
                .map_err(|why| format!("Record {} could not be counted. {why}", i + 1))?;
            rows.insert(key, answers);
        }
        if !pending.is_empty() {
            return Err(format!(
                "The task list has {} missing records. Reconcile all four observations before calculating.",
                pending.len()
            ));
        }
        Ok(Self(rows))
    }
    fn counts(&self) -> [Counts; 4] {
        let mut sums = [Counts::default(); 4];
        for row in self.0.values() {
            for (sum, (before, after)) in sums.iter_mut().zip(row.pairs()) {
                sum.add(before, after);
            }
        }
        sums
    }
}

#[derive(Default, Debug, Clone, Copy, Eq, PartialEq)]
struct Counts {
    wins: usize,
    losses: usize,
    ties: usize,
    excluded: usize,
    usable_losses: usize,
}
impl Counts {
    fn add(&mut self, a: Outcome, b: Outcome) {
        let both = a != Outcome::Invalid && b != Outcome::Invalid;
        self.excluded += usize::from(!both);
        match Change::between(a, b) {
            Change::Win => self.wins += 1,
            Change::Loss => {
                self.losses += 1;
                self.usable_losses += usize::from(both);
            }
            Change::Tie => self.ties += 1,
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let panel = Panel::load(env::args_os().skip(1))?;
    let counts = panel.counts();
    println!(
        "Comparison | Wins | Losses | Ties | Pairs with invalid replies | Losses with both usable"
    );
    for (name, c) in [
        "Unchanged original",
        "Unchanged draft",
        "First edit comparison",
        "Repeated edit comparison",
    ]
    .iter()
    .zip(counts)
    {
        println!(
            "{name} | {} | {} | {} | {} | {}",
            c.wins, c.losses, c.ties, c.excluded, c.usable_losses
        );
    }
    for (id, answers) in &panel.0 {
        if let Some(change) = answers.repeated() {
            let note = if answers.0.contains(&Outcome::Invalid) {
                "includes invalid reply"
            } else {
                "all replies usable"
            };
            println!("Repeated {change:?} on {} ({note})", id.label());
        }
    }
    Ok(if counts[2].losses + counts[3].losses > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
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
    fn the_predeclared_set_catches_absent_rows_and_duplicate_labels() {
        for (args, cause) in [
            (vec!["one,two", "one=pppp"], "missing"),
            (vec!["one,one", "one=pppp"], "repeats"),
            (vec!["one", "one=pppp", "one=pmpp"], "duplicated"),
            (vec!["one", "two=pppp"], "outside"),
            (vec!["one", "one=pm?p"], "unconfirmed"),
            (vec!["one", "one=pmp"], "four outcomes"),
            (vec!["one", "one=pppx"], "unusable"),
        ] {
            assert!(Panel::load(args).unwrap_err().contains(cause), "{cause}");
        }
        let plan = (0..=MAX_CASES)
            .map(|k| k.to_string())
            .collect::<Vec<_>>()
            .join(",");
        assert!(Panel::load([plan]).unwrap_err().contains("too large"));
    }
    #[test]
    fn net_ties_can_hide_different_defects() {
        let data = Panel::load(["a,b,c,d", "a=pmpm", "c=mpmp", "b=ppmm", "d=pipp"]).unwrap();
        let [old, draft, first, later] = data.counts();
        assert_eq!((old.wins, old.losses), (0, 1));
        assert_eq!((draft.wins, draft.losses), (1, 1));
        assert_eq!((first.losses, first.usable_losses), (2, 1));
        assert_eq!((later.losses, later.wins), (1, 1));
        assert_eq!(
            data.0
                .values()
                .filter_map(|x| x.repeated())
                .collect::<Vec<_>>(),
            [Change::Loss, Change::Win]
        );
    }
    #[test]
    fn all_eighty_one_outcomes_preserve_the_denominators() {
        let symbols = ['p', 'm', 'i'];
        let mut cases = Vec::new();
        for a in symbols {
            for b in symbols {
                for c in symbols {
                    for d in symbols {
                        cases.push(format!("{a}{b}{c}{d}"));
                    }
                }
            }
        }
        let plan = cases.join(",");
        let observed =
            Panel::load(std::iter::once(plan).chain(cases.iter().map(|k| format!("{k}={k}"))))
                .unwrap();
        let expected = Counts {
            wins: 18,
            losses: 18,
            ties: 45,
            excluded: 45,
            usable_losses: 9,
        };
        assert_eq!(observed.counts(), [expected; 4]);
        for direction in [Change::Loss, Change::Win] {
            let repeated = observed
                .0
                .values()
                .filter(|x| x.repeated() == Some(direction))
                .collect::<Vec<_>>();
            assert_eq!(repeated.len(), 4);
            assert_eq!(
                repeated
                    .iter()
                    .filter(|x| !x.0.contains(&Outcome::Invalid))
                    .count(),
                1
            );
        }
    }
}
