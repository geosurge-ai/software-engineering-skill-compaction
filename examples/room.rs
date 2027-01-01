//! Compare three readings of one load path. No conversion between bytes and tokens.
use std::{env, ffi::OsString, process::ExitCode};

type Reading = Option<u64>;
type Difference = Option<i128>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pair {
    bare: Reading,
    original: Reading,
    draft: Reading,
}

fn count(value: &str) -> Result<u64, &'static str> {
    if value.is_empty() || value.len() > 20 || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Supply a decimal token count of 1–20 digits. No comparison was made.");
    }
    value
        .parse()
        .map_err(|_| "The token count exceeds the supported 64-bit range.")
}

fn reading(text: &str) -> Result<Reading, &'static str> {
    if text == "?" {
        return Ok(None);
    }
    let mut parts = text.split('+');
    let mut total = 0u64;
    for _ in 0..3 {
        let n = count(
            parts
                .next()
                .ok_or("Each reading needs uncached+read+creation, or ? if incomplete.")?,
        )?;
        total = total
            .checked_add(n)
            .ok_or("These disjoint counts exceed the supported total of 2^64−1.")?;
    }
    if parts.next().is_some() || total == 0 {
        return Err(
            "Supply exactly three disjoint counters with a positive total, or ? for unknown.",
        );
    }
    Ok(Some(total))
}

impl TryFrom<&str> for Pair {
    type Error = &'static str;
    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let mut fields = text.split('/');
        let mut next = || {
            reading(
                fields
                    .next()
                    .ok_or("Supply all three conditions in bare/original/draft order.")?,
            )
        };
        let pair = Self {
            bare: next()?,
            original: next()?,
            draft: next()?,
        };
        if fields.next().is_some() {
            return Err(
                "Each work order requires exactly three conditions in bare/original/draft order.",
            );
        }
        Ok(pair)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Workload {
    allowance: u64,
    tasks: [Pair; 3],
}

fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Workload, &'static str> {
    let budget = args
        .next()
        .ok_or("Supply a shared instruction budget followed by A=, B= and C= readings.")?;
    let allowance = count(
        budget
            .to_str()
            .ok_or("The instruction allowance must use decimal digits.")?,
    )?;
    let mut tasks = [None; 3];
    for arg in args {
        let (key, value) = arg
            .to_str()
            .filter(|s| s.len() <= 192)
            .and_then(|s| s.split_once('='))
            .ok_or("Use a bounded reading such as A=30+0+0/88+0+0/76+0+0.")?;
        let i = match key {
            "A" => 0,
            "B" => 1,
            "C" => 2,
            _ => return Err("Use only A, B and C for three matched work orders."),
        };
        if tasks[i].is_some() {
            return Err("A work order was supplied twice. No comparison was made.");
        }
        tasks[i] = Some(Pair::try_from(value)?);
    }
    let [Some(a), Some(b), Some(c)] = tasks else {
        return Err(
            "Each of A, B and C is required. For missing counters keep its slot and use ?.",
        );
    };
    Ok(Workload {
        allowance,
        tasks: [a, b, c],
    })
}

fn delta(a: Reading, b: Reading) -> Difference {
    Some(i128::from(a?) - i128::from(b?))
}
fn median(values: [Difference; 3]) -> Difference {
    let [a, b, c] = values;
    let mut all = [a?, b?, c?];
    all.sort_unstable();
    Some(all[1])
}
fn display(v: Difference) -> String {
    v.map_or_else(|| "unknown".into(), |n| n.to_string())
}

impl Workload {
    fn columns(&self) -> [[Difference; 3]; 5] {
        let original = self.tasks.map(|p| delta(p.original, p.bare));
        let draft = self.tasks.map(|p| delta(p.draft, p.bare));
        let saved = self.tasks.map(|p| delta(p.original, p.draft));
        let room = |n: Difference| n.map(|v| i128::from(self.allowance) - v);
        [original, draft, saved, original.map(room), draft.map(room)]
    }
    fn report(&self) {
        println!("Input tokens per matched work order. Negative room means over budget.");
        println!(
            "{:22} {:>12} {:>12} {:>12} {:>12}",
            "Measurement", "A", "B", "C", "Median"
        );
        for (name, row) in [
            "Original increment",
            "Draft increment",
            "Paired saving",
            "Original room",
            "Draft room",
        ]
        .into_iter()
        .zip(self.columns())
        {
            let [a, b, c] = row.map(display);
            println!(
                "{name:22} {a:>12} {b:>12} {c:>12} {:>12}",
                display(median(row))
            );
        }
        println!("A saving says nothing about whether the task passed.");
    }
}
fn main() -> ExitCode {
    match parse(env::args_os().skip(1)) {
        Ok(workload) => {
            workload.report();
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(args: &str) -> Result<Workload, &'static str> {
        parse(args.split_whitespace().map(OsString::from))
    }
    #[test]
    fn pair_before_summarising_even_when_the_difference_changes_sign() {
        let w = run(
            "450 C=20+0+0/480+0+0/420+0+0 A=10+0+0/300+100+10/495+0+0 B=50+0+0/880+0+0/850+0+0",
        )
        .unwrap();
        let [original, draft, saved, old_room, new_room] = w.columns();
        assert_eq!(median(original), Some(460));
        assert_eq!(median(draft), Some(485));
        assert_eq!(saved, [Some(-85), Some(30), Some(60)]);
        assert_eq!(median(saved), Some(30));
        assert_eq!(old_room, [Some(50), Some(-380), Some(-10)]);
        assert_eq!(new_room, [Some(-35), Some(-350), Some(50)]);
    }
    #[test]
    fn only_differences_using_the_missing_value_become_unknown() {
        let w = run("0 A=?/3+0+0/4+0+0 B=2+0+0/4+0+0/5+0+0 C=9+0+0/8+0+0/1+0+0").unwrap();
        let [a, b, saved, _, d] = w.columns();
        assert_eq!(median(a), None);
        assert_eq!(median(b), None);
        assert_eq!(median(saved), Some(-1));
        assert_eq!(d, [None, Some(-3), Some(8)]);
        assert_eq!(delta(Some(0), Some(u64::MAX)), Some(-i128::from(u64::MAX)));
    }
    #[test]
    fn malformed_counts_and_mismatched_tasks_fail_before_aggregation() {
        for value in [
            "",
            "0+0+0",
            "1+1",
            "1+1+1+0",
            "-1+0+0",
            "+1+0+0",
            "?+0+1",
            "18446744073709551615+0+1",
            "18446744073709551616+0+0",
        ] {
            assert!(reading(value).is_err(), "{value}");
        }
        assert_eq!(reading("18446744073709551615+0+0"), Ok(Some(u64::MAX)));
        for value in [
            "0",
            "0 A=?/?/? B=?/?/? A=?/?/?",
            "0 A=?/?/? B=?/?/? X=?/?/?",
            "0 A=?/?/? B=?/?/? C=?/?/?/?",
            "0 A=?/?/? B=?/?/? C=?/?",
        ] {
            assert!(run(value).is_err(), "{value}");
        }
    }
}
