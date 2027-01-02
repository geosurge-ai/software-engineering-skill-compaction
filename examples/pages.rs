//! Plan a crossed comparison of two headers and two page allocations.
//! Sizes include separators. Count bytes without inspecting page contents.
use std::{env, num::NonZeroU32, process::ExitCode};

const MAX_PAGES: usize = 4096;
const USAGE: &str = "Supply budget, original header, draft header, target page number and 1–4096 complete page sizes in order. Count bytes including separators.";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Packet {
    bytes: u64,
    pages: usize,
    supplied: bool,
}

struct Plan {
    budget: u64,
    conditions: [Packet; 5],
}

fn positive(text: &str) -> Result<NonZeroU32, &'static str> {
    if text.len() > 10 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Each value must be a positive decimal integer of at most ten digits.");
    }
    text.parse()
        .map_err(|_| "Each value must be between 1 and 4294967295. No allocation was made.")
}

fn plan<'a>(args: impl Iterator<Item = &'a str>) -> Result<Plan, &'static str> {
    let numbers = args
        .take(MAX_PAGES + 5)
        .map(positive)
        .collect::<Result<Vec<_>, _>>()?;
    let [budget, original, draft, target, pages @ ..] = numbers.as_slice() else {
        return Err(USAGE);
    };
    if pages.is_empty() || pages.len() > MAX_PAGES {
        return Err(USAGE);
    }
    let target = usize::try_from(target.get())
        .map_err(|_| "The target index exceeds the platform range.")?;
    if target > pages.len() {
        return Err("The target is one-based and must identify an existing page.");
    }
    let [budget, original, draft] = [budget, original, draft].map(|n| u64::from(n.get()));
    if original > budget || draft > budget {
        return Err(
            "A header alone exceeds the allowance. Review the fixed cost before adding pages.",
        );
    }
    // One header and at most 4096 lengths of at most 2^32−1 bytes fit in u64.
    let fit = |header: u64| {
        let mut bytes = 0;
        let mut count = 0;
        for page in pages {
            let next = bytes + u64::from(page.get());
            if header + next > budget {
                break;
            }
            bytes = next;
            count += 1;
        }
        (bytes, count)
    };
    let packet = |header, (bytes, pages)| Packet {
        bytes: header + bytes,
        pages,
        supplied: target <= pages,
    };
    let before = fit(original);
    let after = fit(draft);
    Ok(Plan {
        budget,
        conditions: [
            packet(original, before),
            packet(draft, after),
            packet(draft, before),
            packet(original, after),
            packet(0, before),
        ],
    })
}

fn run() -> Result<(), &'static str> {
    let raw = env::args_os()
        .skip(1)
        .take(MAX_PAGES + 5)
        .collect::<Vec<_>>();
    let args = raw
        .iter()
        .map(|s| s.to_str().ok_or(USAGE))
        .collect::<Result<Vec<_>, _>>()?;
    let p = plan(args.into_iter())?;
    println!("Condition                         bytes   pages   target      excess");
    for (label, c) in [
        "A  Original, original pages",
        "B  Draft, draft pages",
        "C  Draft, original pages",
        "D  Original, draft pages",
        "E  Pages from A alone",
    ]
    .into_iter()
    .zip(p.conditions)
    {
        println!(
            "{label:<30} {:>8} {:>7}   {:<8} {:>9}",
            c.bytes,
            c.pages,
            if c.supplied { "supplied" } else { "omitted" },
            c.bytes.saturating_sub(p.budget)
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(s: &str) -> Result<Plan, &'static str> {
        plan(s.split_whitespace())
    }

    #[test]
    fn swapping_pages_can_break_the_allowance() {
        let p = parse("8192 5200 2700 3 1200 1150 1190 1800").unwrap();
        assert_eq!(
            p.conditions.map(|x| x.bytes),
            [7550, 8040, 5050, 10540, 2350]
        );
        assert_eq!(p.conditions.map(|x| x.pages), [2, 4, 2, 4, 2]);
        assert_eq!(
            p.conditions.map(|x| x.supplied),
            [false, true, false, true, false]
        );
        assert_eq!(p.conditions[3].bytes - p.budget, 2348);
    }

    #[test]
    fn never_skip_a_page_or_give_the_target_priority() {
        let left = parse("10 4 4 1 6 8 1").unwrap();
        let right = parse("10 4 4 3 6 8 1").unwrap();
        for (a, b) in left.conditions.into_iter().zip(right.conditions) {
            assert_eq!(a.pages, 1);
            assert_eq!(a.bytes, b.bytes);
            assert!(a.supplied && !b.supplied);
        }
        let none = parse("10 10 10 2 11 1").unwrap();
        assert!(none.conditions.iter().all(|x| x.pages == 0 && !x.supplied));
    }

    #[test]
    fn all_small_budgets_match_an_independent_prefix_enumeration() {
        for budget in 3..=16 {
            for old in 1..=budget {
                for new in 1..=budget {
                    let p = parse(&format!("{budget} {old} {new} 2 2 5 1")).unwrap();
                    let fit = |header: u64| {
                        [0, 2, 7, 8]
                            .into_iter()
                            .rposition(|n| n + header <= budget)
                            .unwrap()
                    };
                    let a = fit(old);
                    let b = fit(new);
                    assert_eq!(p.conditions.map(|c| c.pages), [a, b, a, b, a]);
                    for c in p.conditions {
                        assert_eq!(c.supplied, c.pages >= 2);
                    }
                }
            }
        }
    }

    #[test]
    fn reject_an_invented_target_or_truncated_list() {
        for s in [
            "1 1 1 1",
            "1 1 1 0 1",
            "1 1 1 2 1",
            "1 2 1 1 1",
            "1 1 1 1 0",
            "1 1 1 1 +1",
            "1 1 1 1 4294967296",
        ] {
            assert!(parse(s).is_err());
        }
        assert!(plan(std::iter::repeat("1").take(4 + MAX_PAGES)).is_ok());
        assert!(plan(std::iter::repeat("1")).is_err());
        let max = parse("4294967295 4294967295 1 1 4294967294").unwrap();
        assert_eq!(max.conditions[3].bytes, 8589934589);
    }
}
