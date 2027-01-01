//! Offline replay of a development search. The operator owns the pass rule.
use std::{env, num::NonZeroU32, process::ExitCode};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ResultAt {
    Hold,
    Pass(NonZeroU32),
}

#[derive(Clone, PartialEq, Eq, Debug)]
enum Step {
    Try(usize),
    Lock {
        index: usize,
        tokens: NonZeroU32,
        reversal: bool,
        untested: Box<[usize]>,
    },
    Retain {
        untested: Box<[usize]>,
    },
}

struct Plan {
    original: NonZeroU32,
    first: usize,
    count: usize,
}

fn number(text: &str, field: &str) -> Result<u32, String> {
    if text.len() <= 10
        && text.bytes().all(|b| b.is_ascii_digit())
        && let Ok(value) = text.parse::<u32>()
    {
        return Ok(value);
    }
    Err(format!(
        "Expected a nonnegative decimal integer for {field}. No decision made."
    ))
}

impl Plan {
    fn parse(original: &str, count: &str, first: &str) -> Result<Self, String> {
        let original = NonZeroU32::new(number(original, "original token cost")?)
            .ok_or("An original cost of zero leaves no room to save tokens.")?;
        let count = number(count, "candidate count")? as usize;
        let first = number(first, "first cut")? as usize;
        if !(1..=64).contains(&count) || first >= count {
            return Err(format!(
                "Expected 1 to 64 candidates and a zero-based starting index below the count. Got {count} candidates and start {first}."
            ));
        }
        Ok(Self {
            original,
            first,
            count,
        })
    }

    fn result(&self, item: &str, expected: usize) -> Result<ResultAt, String> {
        let (key, value) = item
            .split_once('=')
            .ok_or("Use INDEX=hold or INDEX=TOKENS for each completed comparison.")?;
        let actual = number(key, "attempt number")? as usize;
        if actual != expected {
            return Err(format!(
                "Expected the result of cut {expected}, received cut {actual}. Check the saved order and do not repeat a completed call."
            ));
        }
        if value == "hold" {
            return Ok(ResultAt::Hold);
        }
        let cost = NonZeroU32::new(number(value, "passing cost")?).ok_or(
            "A passing cost must be measured and positive. Record a hold when the cost gate fails.",
        )?;
        if cost >= self.original {
            return Err(format!(
                "A passing edit must save input. Found {cost} tokens against {}. Record a hold.",
                self.original
            ));
        }
        Ok(ResultAt::Pass(cost))
    }

    fn replay<'a>(&self, results: impl IntoIterator<Item = &'a str>) -> Result<Step, String> {
        let mut results = results.into_iter();
        let mut tried = vec![None; self.count];
        let (mut low, mut high) = (0, self.count);
        let mut next = Some(self.first);
        while let Some(index) = next {
            let Some(item) = results.next() else {
                return Ok(Step::Try(index));
            };
            let outcome = self.result(item, index)?;
            tried[index] = Some(outcome);
            // The final longer neighbour is diagnostic. Never reopen the interval.
            if low == high {
                break;
            }
            match outcome {
                ResultAt::Hold => low = index + 1,
                ResultAt::Pass(_) => high = index,
            }
            next = if low < high {
                Some(low + (high - low - 1) / 2)
            } else if high + 1 < self.count && tried[high + 1].is_none() {
                Some(high + 1)
            } else {
                None
            };
        }
        if results.next().is_some() {
            return Err(
                "The search already finished. Do not mix transfer results into development.".into(),
            );
        }
        let best = tried
            .iter()
            .enumerate()
            .filter_map(|(i, &r)| match r {
                Some(ResultAt::Pass(cost)) => Some((cost, i)),
                _ => None,
            })
            .min();
        let untested = tried
            .iter()
            .enumerate()
            .filter_map(|(i, r)| r.is_none().then_some(i))
            .collect();
        let Some((tokens, index)) = best else {
            return Ok(Step::Retain { untested });
        };
        let reversal = tried[high + 1..].contains(&Some(ResultAt::Hold));
        Ok(Step::Lock {
            index,
            tokens,
            reversal,
            untested,
        })
    }
}

fn decide(args: &[String]) -> Result<Step, String> {
    let [original, count, first, results @ ..] = args else {
        return Err(
            "Use next_cut ORIGINAL_TOKENS COUNT FIRST_INDEX [INDEX=hold | INDEX=TOKENS]...".into(),
        );
    };
    Plan::parse(original, count, first)?.replay(results.iter().map(String::as_str))
}

fn coverage(untested: &[usize], before: Option<usize>) {
    if untested.is_empty() {
        println!("Every proposed cut has a development result.");
    } else {
        println!("Untested cuts in development: {untested:?}.");
        if let Some(index) = before {
            let shorter = untested.partition_point(|i| *i < index);
            if shorter > 0 {
                println!(
                    "Skipped cuts with fewer bytes than the lock: {:?}.",
                    &untested[..shorter]
                );
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).take(68).collect();
    match decide(&args) {
        Ok(Step::Try(i)) => println!("Next development comparison uses cut {i}."),
        Ok(Step::Retain { untested }) => {
            println!("Keep the original. No tested cut passed.");
            coverage(&untested, None);
        }
        Ok(Step::Lock {
            index,
            tokens,
            reversal,
            untested,
        }) => {
            println!(
                "Lock cut {index} at {tokens} tokens for fresh transfer. Lowest measured cost among tested passes."
            );
            coverage(&untested, Some(index));
            if reversal {
                println!(
                    "A longer cut failed after a shorter one passed. Treat untested lengths as unknown."
                );
            }
        }
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries_and_wrong_order_are_explicit() {
        for (count, start) in [("0", "0"), ("65", "0"), ("2", "2"), ("2", "-1")] {
            assert!(Plan::parse("800", count, start).is_err());
        }
        let p = Plan::parse("800", "4", "1").unwrap();
        assert_eq!(p.replay([]), Ok(Step::Try(1)));
        assert_eq!(p.replay(["1=hold"]), Ok(Step::Try(2)));
        assert_eq!(p.replay(["1=150"]), Ok(Step::Try(0)));
        assert!(
            p.replay(["2=hold"])
                .unwrap_err()
                .contains("Expected the result of cut 1")
        );
        assert!(
            p.replay(["1=hold", "1=10"])
                .unwrap_err()
                .contains("Expected the result of cut 2")
        );
        assert!(p.replay(["1=800"]).unwrap_err().contains("must save input"));
        assert!(p.replay(["1=0"]).is_err());
        assert!(
            p.replay(["1=120", "0=90", "2=hold"])
                .unwrap_err()
                .contains("already finished")
        );
    }

    #[test]
    fn use_measured_cost_and_disclose_a_reversal() {
        let p = Plan::parse("800", "4", "1").unwrap();
        assert_eq!(p.replay(["1=150", "0=hold"]), Ok(Step::Try(2)));
        assert_eq!(
            p.replay(["1=150", "0=hold", "2=120"]),
            Ok(Step::Lock {
                index: 2,
                tokens: NonZeroU32::new(120).unwrap(),
                reversal: false,
                untested: Box::new([3]),
            })
        );
        assert_eq!(
            p.replay(["1=150", "0=hold", "2=hold"]),
            Ok(Step::Lock {
                index: 1,
                tokens: NonZeroU32::new(150).unwrap(),
                reversal: true,
                untested: Box::new([3]),
            })
        );
    }

    #[test]
    fn skipping_the_best_cut_need_not_produce_an_observed_reversal() {
        let p = Plan::parse("800", "4", "1").unwrap();
        assert_eq!(
            p.replay(["1=hold", "2=315", "3=512"]),
            Ok(Step::Lock {
                index: 2,
                tokens: NonZeroU32::new(315).unwrap(),
                reversal: false,
                untested: Box::new([0])
            })
        );
        assert_eq!(
            p.replay(["1=hold", "2=hold", "3=hold"]),
            Ok(Step::Retain {
                untested: Box::new([0])
            })
        );
        let edge = Plan::parse("800", "64", "63").unwrap();
        assert_eq!(
            edge.replay(["63=hold"]),
            Ok(Step::Retain {
                untested: (0..63).collect()
            })
        );
    }

    #[test]
    fn every_outcome_pattern_up_to_eight_cuts_terminates_without_a_repeat() {
        for n in 1..=8 {
            for first in 0..n {
                let plan = Plan::parse("100", &n.to_string(), &first.to_string()).unwrap();
                for mask in 0..(1 << n) {
                    let mut attempts = Vec::<String>::new();
                    let mut seen = 0_u32;
                    let decision = loop {
                        match plan.replay(attempts.iter().map(String::as_str)).unwrap() {
                            Step::Try(i) => {
                                assert!(i < n && seen & (1 << i) == 0);
                                seen |= 1 << i;
                                let result = if mask & (1 << i) != 0 {
                                    (i + 1).to_string()
                                } else {
                                    "hold".into()
                                };
                                attempts.push(format!("{i}={result}"));
                            }
                            done => break done,
                        }
                    };
                    let passing = seen & mask;
                    let untested = (0..n).filter(|i| seen & (1 << i) == 0).collect();
                    if passing == 0 {
                        assert_eq!(decision, Step::Retain { untested });
                    } else {
                        let j = passing.trailing_zeros() as usize;
                        let reversal = (j + 1..n).any(|i| (seen & !mask) & (1 << i) != 0);
                        assert_eq!(
                            decision,
                            Step::Lock {
                                index: j,
                                tokens: NonZeroU32::new(j as u32 + 1).unwrap(),
                                reversal,
                                untested
                            }
                        );
                    }
                    // If the pass pattern is monotone, no earlier pass was skipped.
                    if (mask + (mask & mask.wrapping_neg())) == (1 << n) {
                        assert_eq!(passing.trailing_zeros(), mask.trailing_zeros());
                    }
                }
            }
        }
    }
}
