//! Offline check for rows that expose a particular change in behaviour.
use decision_check::Table;
use std::{env, ffi::OsString, process::ExitCode};

const CAP: usize = 32;

struct Panel {
    sampled: u32,
    reachable: u32,
    faults: Box<[u32]>,
}

fn mask(text: &str, name: &str) -> Result<u32, String> {
    if text.len() == 8
        && text.bytes().all(|c| c.is_ascii_hexdigit())
        && let Ok(n) = u32::from_str_radix(text, 16)
    {
        return Ok(n);
    }
    Err(format!(
        "Supply eight hexadecimal digits for {name}. No sample was assessed."
    ))
}

impl Panel {
    fn parse(args: &[OsString]) -> Result<Self, String> {
        let [key, space, sample, others @ ..] = args else {
            return Err("Supply the reference mask, reachable mask, sample mask and one or more faulty rules.".into());
        };
        if !(1..=CAP).contains(&others.len()) {
            return Err(format!(
                "Expected 1 to {CAP} faulty rules, received {}. Check the planned faults.",
                others.len()
            ));
        }
        fn text(v: &OsString) -> Result<&str, &'static str> {
            v.to_str()
                .ok_or("Arguments must be UTF-8. No sample was assessed.")
        }
        let key = mask(text(key)?, "the independently checked reference")?;
        let reachable = mask(text(space)?, "reachable rows")?;
        let sampled = mask(text(sample)?, "sampled rows")?;
        if reachable == 0 || sampled & !reachable != 0 {
            return Err("At least one state must be reachable and every sampled row must be reachable. Recheck the state model.".into());
        }
        let mut faults = Vec::with_capacity(others.len());
        for (i, rule) in others.iter().enumerate() {
            let change = Table::rule(text(rule)?)
                .map_err(|why| format!("Cannot evaluate fault {}. {why}", i + 1))?;
            faults.push(key ^ change.mask());
        }
        Ok(Self {
            sampled,
            reachable,
            faults: faults.into_boxed_slice(),
        })
    }

    fn checks(&self) -> impl Iterator<Item = Check> + '_ {
        self.faults.iter().enumerate().map(|(i, &diff)| {
            let other = self
                .faults
                .iter()
                .enumerate()
                .filter(|(j, _)| i != *j)
                .fold(0, |bits, (_, d)| bits | d);
            let possible = diff & self.reachable;
            let seen = possible & self.sampled;
            Check {
                possible,
                seen,
                exclusive: seen & !other,
            }
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Check {
    possible: u32,
    seen: u32,
    exclusive: u32,
}

impl Check {
    fn result(self) -> &'static str {
        match (self.possible, self.seen, self.exclusive) {
            (0, _, _) => "no reachable difference",
            (_, 0, _) => "unseen difference",
            (_, _, 0) => "only shared witnesses",
            _ => "separate witness",
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).take(CAP + 4).collect();
    let panel = match Panel::parse(&args) {
        Ok(p) => p,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::from(2);
        }
    };
    println!("fault  reachable  sampled   exclusive  finding");
    let mut uncovered = false;
    for (i, c) in panel.checks().enumerate() {
        println!(
            "{:>5}  {:08x}   {:08x}  {:08x}   {}",
            i + 1,
            c.possible,
            c.seen,
            c.exclusive,
            c.result()
        );
        uncovered |= c.seen == 0;
    }
    if uncovered {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn panel(space: &str, sample: &str) -> Panel {
        Panel::parse(&["a2a2a2a2", space, sample, "a & !b", "a"].map(OsString::from)).unwrap()
    }
    #[test]
    fn refusing_all_exceptions_can_clear_the_near_miss() {
        let one = panel("ffffffff", "00000008");
        let v = one.checks().collect::<Vec<_>>();
        assert_eq!(
            v[0],
            Check {
                possible: 0x80808080,
                seen: 0,
                exclusive: 0
            }
        );
        assert_eq!(
            v[1],
            Check {
                possible: 0x08080808,
                seen: 8,
                exclusive: 8
            }
        );
        let both = panel("ffffffff", "00000088");
        assert_eq!(
            both.checks().map(|c| c.exclusive).collect::<Vec<_>>(),
            [128, 8]
        );
        assert_eq!(
            panel("0000000f", "00000008")
                .checks()
                .next()
                .unwrap()
                .possible,
            0
        );
    }
    #[test]
    fn equivalent_behaviour_cannot_have_a_separate_witness() {
        let p = Panel::parse(
            &[
                "a2a2a2a2", "ffffffff", "ffffffff", "a&!b", "!b&a", "a&(!b|c)",
            ]
            .map(OsString::from),
        )
        .unwrap();
        let v = p.checks().collect::<Vec<_>>();
        assert_eq!(v[0].result(), "only shared witnesses");
        assert_eq!(v[0], v[1]);
        assert_eq!(v[2].result(), "no reachable difference");
    }
    #[test]
    fn distinguish_unmeasured_from_impossible() {
        for seen in 0u32..256 {
            let p = panel("000000ff", &format!("{seen:08x}"));
            for (fault, c) in p.checks().enumerate() {
                let (mut reachable, mut sampled) = (0, 0);
                for i in 0..8 {
                    let [valid, large, approved] = [1, 2, 4].map(|b| i & b != 0);
                    let send = valid && (!large || approved);
                    let changed = if fault == 0 { valid && !large } else { valid };
                    if changed != send {
                        reachable |= 1 << i;
                        sampled |= seen & (1 << i);
                    }
                }
                assert_eq!(
                    c,
                    Check {
                        possible: reachable,
                        seen: sampled,
                        exclusive: sampled
                    }
                );
            }
        }
    }
    #[test]
    fn stop_on_invalid_inputs() {
        for args in [
            vec!["a2a2a2a2", "0000000f", "00000080", "a"],
            vec!["a2a2a2a2", "00000000", "00000000", "a"],
            vec!["a2a2a2a2", "ffffffff", "00000001"],
            vec!["a2a2a2a2", "ffffffff", "00000001", "a && b"],
            vec!["123", "ffffffff", "00000001", "a"],
        ] {
            assert!(
                Panel::parse(&args.into_iter().map(OsString::from).collect::<Vec<_>>()).is_err()
            );
        }
        assert!(Panel::parse(&vec![OsString::from("00000001"); CAP + 4]).is_err());
    }
}
