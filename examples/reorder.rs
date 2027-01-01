//! Compare two five-flag decisions after changing which letter names each observation.
use decision_check::Table;
use std::{env, ffi::OsString, process::ExitCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Order([usize; 5]);

impl Order {
    // Position i in this array gives the original observation shown at new position i.
    fn parse(text: &str) -> Result<Self, String> {
        let letters: [u8; 5] = text.as_bytes().try_into().map_err(|_| {
            format!("The reordered form needs five ASCII letters to cover every flag. Received {} bytes.", text.len())
        })?;
        let mut positions = [0; 5];
        for (i, letter) in letters.into_iter().enumerate() {
            if !(b'a'..=b'e').contains(&letter) {
                return Err(format!(
                    "Position {} needs an original flag from a to e. No comparison ran.",
                    i + 1
                ));
            }
            let source = usize::from(letter - b'a');
            if positions[..i].contains(&source) {
                return Err(format!(
                    "Position {} repeats flag {}. Each observation must occur once.",
                    i + 1,
                    char::from(letter)
                ));
            }
            positions[i] = source;
        }
        Ok(Self(positions))
    }

    fn restore(self, shown: Table) -> Table {
        Table::from_oracle(|original| {
            let shown_row = self.0.into_iter().enumerate().fold(0, |row, (i, source)| {
                row | (u32::from(original[source]) << i)
            });
            shown.mask() & (1 << shown_row) != 0
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Check {
    lost: u32,
    gained: u32,
    wrong_both: u32,
}

impl Check {
    fn compare(oracle: Table, first: Table, second: Table) -> Self {
        let before = oracle.mask() ^ first.mask();
        let after = oracle.mask() ^ second.mask();
        Self {
            lost: (!before & after).count_ones(),
            gained: (before & !after).count_ones(),
            wrong_both: (before & after).count_ones(),
        }
    }

    fn exact(self) -> bool {
        self.lost == 0 && self.gained == 0 && self.wrong_both == 0
    }
}

fn compare(args: impl Iterator<Item = OsString>) -> Result<Check, String> {
    let args: Vec<_> = args.take(5).collect();
    let [order, oracle, first, second] = args.as_slice() else {
        return Err(
            "Supply ORDER REFERENCE FIRST SECOND. Quote each rule as a single argument.".into(),
        );
    };
    let parse = |arg: &OsString, role| {
        let text = arg
            .to_str()
            .ok_or_else(|| format!("The {role} rule must be UTF-8. No comparison ran."))?;
        Table::rule(text).map_err(|e| format!("Cannot score the {role} rule. {e}"))
    };
    let order = Order::parse(
        order
            .to_str()
            .ok_or("Use a five-letter ASCII order to identify the inputs.")?,
    )?;
    Ok(Check::compare(
        parse(oracle, "reference")?,
        parse(first, "first")?,
        order.restore(parse(second, "reordered")?),
    ))
}

fn main() -> ExitCode {
    match compare(env::args_os().skip(1)) {
        Ok(result) => {
            println!(
                "Of 32 rows, {} lost, {} gained and {} wrong both times.",
                result.lost, result.gained, result.wrong_both
            );
            if result.exact() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evaluate(args: &[&str]) -> Result<Check, String> {
        compare(args.iter().map(OsString::from))
    }

    #[test]
    fn the_same_decision_has_different_labels() {
        let good = evaluate(&["eabcd", "a & b & c", "c & a & b", "b & c & d"]).unwrap();
        assert!(good.exact());
        let copied = evaluate(&["eabcd", "a & b & c", "a & b & c", "a & b & c"]).unwrap();
        assert_eq!(
            copied,
            Check {
                lost: 4,
                gained: 0,
                wrong_both: 0
            }
        );
        let both = evaluate(&["eabcd", "a & b & c", "0", "0"]).unwrap();
        assert!(!both.exact());
        assert_eq!(both.wrong_both, 4);
        let cancel = evaluate(&["abcde", "1", "a", "b"]).unwrap();
        assert_eq!(
            cancel,
            Check {
                lost: 8,
                gained: 8,
                wrong_both: 8
            }
        );
    }

    #[test]
    fn reject_invalid_input_before_scoring() {
        for (args, reason) in [
            (["abcdd", "1", "0", "0"], "repeats"),
            (["abcdn", "1", "0", "0"], "Position 5"),
            (["abc", "1", "0", "0"], "five ASCII letters"),
            (["abcde", "?", "0", "0"], "reference"),
            (["abcde", "1", "&", "0"], "first"),
            (["abcde", "1", "0", "|"], "reordered"),
        ] {
            assert!(evaluate(&args).unwrap_err().contains(reason));
        }
        assert!(
            evaluate(&["abcde", "1", "1"])
                .unwrap_err()
                .contains("Supply")
        );
        assert!(
            evaluate(&["abcde", "1", "1", "1", "1"])
                .unwrap_err()
                .contains("Supply")
        );
    }

    #[test]
    fn each_possible_order_restores_every_individual_row() {
        let mut valid = 0;
        for mut n in 0..5usize.pow(5) {
            let bytes = [(); 5].map(|_| {
                let b = b'a' + (n % 5) as u8;
                n /= 5;
                b
            });
            let Ok(order) = Order::parse(std::str::from_utf8(&bytes).unwrap()) else {
                continue;
            };
            valid += 1;
            for row in 0..32 {
                // Invert the transformation by finding each original name in the displayed order.
                let mut expected = 0;
                for name in b'a'..=b'e' {
                    let i = bytes.iter().position(|&b| b == name).unwrap();
                    if row & (1 << i) != 0 {
                        expected |= 1 << (name - b'a');
                    }
                }
                assert_eq!(
                    order.restore(Table::from_mask(1 << row)).mask(),
                    1 << expected
                );
            }
        }
        assert_eq!(valid, 120);
    }
}
