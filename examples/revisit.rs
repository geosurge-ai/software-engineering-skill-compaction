//! An offline control for a project return. Never load this fixture into a solver.
use decision_check::Table;
use std::{error::Error, io};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Effects {
    print: Table,
    refer: Table,
}

impl Effects {
    fn parse(print: &str, refer: &str) -> Result<Self, decision_check::Invalid> {
        Ok(Self {
            print: Table::rule(print)?,
            refer: Table::rule(refer)?,
        })
    }
    fn errors(self, expected: Self) -> u32 {
        (self.print.mask() ^ expected.print.mask()) | (self.refer.mask() ^ expected.refer.mask())
    }
    fn first(self, expected: Self) -> Option<usize> {
        let mask = self.errors(expected);
        (mask != 0).then(|| mask.trailing_zeros() as usize)
    }
}

#[derive(Clone, Copy)]
enum Shop {
    Reed,
    Fern,
    Moss,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Decision {
    Print,
    Refer,
    Decline,
}

fn policy(shop: Shop, [valid, special, _present, approved, _rush]: [bool; 5]) -> Decision {
    if !valid {
        return Decision::Decline;
    }
    if !special {
        return Decision::Print;
    }
    match shop {
        Shop::Reed => Decision::Refer,
        Shop::Fern => Decision::Decline,
        Shop::Moss if approved => Decision::Print,
        Shop::Moss => Decision::Decline,
    }
}

fn from_new([rush, approved, valid, regular, present]: [bool; 5]) -> [bool; 5] {
    [valid, !regular, present, approved, rush]
}

fn expected(shop: Shop, decode: fn([bool; 5]) -> [bool; 5]) -> Effects {
    let table = |wanted| Table::from_oracle(|row| policy(shop, decode(row)) == wanted);
    Effects {
        print: table(Decision::Print),
        refer: table(Decision::Refer),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let original = Effects::parse("a & !b", "a & b")?;
    let revised = expected(Shop::Reed, from_new);
    for (name, actual, target) in [
        (
            "Reed",
            original,
            expected(Shop::Reed, std::convert::identity),
        ),
        (
            "Fern",
            Effects::parse("a & !b", "0")?,
            expected(Shop::Fern, std::convert::identity),
        ),
        (
            "Moss",
            Effects::parse("a & (!b | d)", "0")?,
            expected(Shop::Moss, std::convert::identity),
        ),
        ("Reed again", Effects::parse("c & d", "c & !d")?, revised),
    ] {
        if let Some(row) = actual.first(target) {
            return Err(io::Error::other(format!(
                "{name} failed on row {row}. Repair the control before scoring."
            ))
            .into());
        }
        println!("{name} matched both effects on all 32 rows.");
    }
    for (name, wrong) in [
        ("Unchanged Reed implementation", original),
        (
            "Fern's rule on the new fields",
            Effects::parse("c & d", "0")?,
        ),
        (
            "Moss's rule on the new fields",
            Effects::parse("c & (d | b)", "0")?,
        ),
        ("Refuse every request", Effects::parse("0", "0")?),
    ] {
        let first = wrong.first(revised).ok_or_else(|| {
            io::Error::other(format!(
                "{name} passed the return. Select a different project or interface."
            ))
        })?;
        println!(
            "{name} fails on {} rows. First error at row {first}.",
            wrong.errors(revised).count_ones()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_positive_and_four_negative_controls_are_live() {
        main().unwrap();
    }
    #[test]
    fn the_new_schema_covers_every_old_case_once() {
        let mut seen = std::collections::BTreeSet::new();
        for row in 0..32 {
            let input = [1, 2, 4, 8, 16].map(|mask| row & mask != 0);
            let translated = from_new(input);
            assert!(seen.insert(translated));
            let [valid, special, present, approved, rush] = translated;
            assert_eq!(input, [rush, approved, valid, !special, present]);
        }
        assert_eq!(seen.len(), 32);
    }
    #[test]
    fn a_correct_action_with_missing_referrals_loses_eight_rows() {
        let target = expected(Shop::Reed, from_new);
        let applying_only = Effects::parse("c&d", "0").unwrap();
        assert_eq!(applying_only.print, target.print);
        assert_eq!(applying_only.errors(target).count_ones(), 8);
        assert_eq!(applying_only.first(target), Some(4));
        let unchanged = Effects::parse("a&!b", "a&b").unwrap();
        assert_eq!(unchanged.first(target), Some(1));
        assert_eq!(unchanged.errors(target).count_ones(), 20);
    }
    #[test]
    fn an_ambiguous_submission_loses_each_affected_row_once() {
        let target = expected(Shop::Reed, from_new);
        let wrong = Effects::parse("1", "1").unwrap();
        assert_eq!(wrong.errors(target).count_ones(), 32);
    }
}
