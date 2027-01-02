//! Offline example. The person holding the keys joins blinded sheets after marking.
use std::collections::{BTreeMap, BTreeSet};

type Checks = [bool; 4];
const FULL: Checks = [true; 4];
const NEAR: Checks = [true, true, true, false];
const MISS: Checks = [true, false, true, true];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Concern {
    AmbiguousTask,
    PossibleDisclosure,
}

#[derive(Clone, Copy)]
struct Sheet<'a> {
    // Sender's private key in order of unaided, original, edit, full, near.
    ids: [&'a str; 5],
    // The returned sheet may have an entirely different order.
    votes: [(&'a str, Checks); 5],
    concern: Option<Concern>,
}

#[derive(Debug, PartialEq, Eq)]
struct Reading {
    accepted: [bool; 3],
    controls_match: bool,
    concern: Option<Concern>,
}

impl Sheet<'_> {
    fn align(self) -> Result<Reading, &'static str> {
        let ids = BTreeSet::from(self.ids);
        if ids.len() != 5 || ids.iter().any(|id| id.trim().is_empty()) {
            return Err("Each answer needs its own nonempty identifier. Check the original sheet.");
        }
        let marks = BTreeMap::from(self.votes);
        if marks.len() != 5 || !marks.keys().copied().eq(ids) {
            return Err("The returned identifiers differ from the assignment. Withhold this pair.");
        }
        let [bare, source, edit, full, near] = self.ids.map(|id| marks[id]);
        Ok(Reading {
            accepted: [bare, source, edit].map(|v| v == FULL),
            controls_match: full == FULL && near == NEAR,
            concern: self.concern,
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Compared {
    readings: [Reading; 2],
    calibrated: bool,
    accepted: [bool; 3],
    change: [i32; 2],
}

fn compare(a: Sheet<'_>, b: Sheet<'_>) -> Result<Compared, &'static str> {
    if a.ids.iter().any(|id| b.ids.contains(id)) {
        return Err(
            "The two sheets share identifiers. Check the blind assignments before scoring.",
        );
    }
    let readings = [a.align()?, b.align()?];
    let calibrated = readings
        .iter()
        .all(|r| r.controls_match && r.concern.is_none());
    let accepted = std::array::from_fn(|i| readings.iter().all(|r| r.accepted[i]));
    let change = readings.each_ref().map(|r| {
        let [_, original, edit] = r.accepted;
        i32::from(edit) - i32::from(original)
    });
    Ok(Compared {
        readings,
        calibrated,
        accepted,
        change,
    })
}

// Fictional marks, already returned. The labels are only for this illustration.
fn sheets(labels: [&'static str; 10], scores: [[Checks; 2]; 2]) -> [Sheet<'static>; 2] {
    std::array::from_fn(|i| {
        let ids = std::array::from_fn(|j| labels[5 * i + j]);
        let [source, edit] = scores[i];
        let grades = [MISS, source, edit, FULL, NEAR];
        let mut votes = std::array::from_fn(|j| (ids[j], grades[j]));
        votes.sort_unstable_by_key(|row| row.0);
        Sheet {
            ids,
            votes,
            concern: None,
        }
    })
}

fn examples() -> [(&'static str, [Sheet<'static>; 2]); 6] {
    let win = [MISS, FULL];
    let tie = [FULL, FULL];
    let loss = [FULL, MISS];
    let mut disclosure = sheets(
        ["xk", "ah", "js", "ir", "jb", "ze", "ui", "qn", "yx", "eq"],
        [win, win],
    );
    disclosure[1].concern = Some(Concern::PossibleDisclosure);
    let mut ambiguous = sheets(
        ["xy", "jl", "we", "ga", "rq", "no", "la", "op", "mb", "fs"],
        [loss, loss],
    );
    ambiguous[0].concern = Some(Concern::AmbiguousTask);
    let mut controls = sheets(
        ["dy", "ai", "gf", "um", "vu", "jh", "dr", "ug", "rt", "bf"],
        [win, win],
    );
    // The result is a rejection as expected, but for the wrong reason.
    controls[1].votes[0] = ("bf", MISS);
    [
        (
            "Move a visitor",
            sheets(
                ["kk", "dx", "em", "hf", "nj", "et", "ca", "yz", "sb", "rb"],
                [loss, loss],
            ),
        ),
        (
            "Cancel a block",
            sheets(
                ["jm", "wo", "ar", "bs", "ln", "sv", "yv", "ua", "yh", "co"],
                [tie, win],
            ),
        ),
        (
            "Reserve a row",
            sheets(
                ["hk", "wv", "au", "cu", "tf", "zi", "ex", "gu", "ph", "rs"],
                [win, tie],
            ),
        ),
        ("Swap seats", disclosure),
        ("Hold a queue", ambiguous),
        ("Split a row", controls),
    ]
}

fn main() -> Result<(), &'static str> {
    let results = examples()
        .map(|(name, [a, b])| compare(a, b).map(|result| (name, result)))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    let mut interval = [0; 2];
    let mut net = 0;
    for (name, result) in results {
        let [left, right] = result.change;
        let [bare, original, edit] = result.accepted;
        println!("{name} | accepted {bare}/{original}/{edit} | changes {left:+}/{right:+}");
        if result.calibrated {
            interval[0] += left.min(right);
            interval[1] += left.max(right);
            net += i32::from(edit) - i32::from(original);
        } else {
            for (index, reading) in result.readings.iter().enumerate() {
                if let Some(reason) = reading.concern {
                    let why = match reason {
                        Concern::AmbiguousTask => "the task is ambiguous",
                        Concern::PossibleDisclosure => "the answer may reveal the guide",
                    };
                    println!("  Set aside. Reader {} thinks {why}.", index + 1);
                }
                if !reading.controls_match {
                    println!("  Set aside. Reader {} missed a control.", index + 1);
                }
            }
        }
    }
    println!(
        "Calibrated net requiring both readers {net:+}. With one whole reading per pair {:+} to {:+}.",
        interval[0], interval[1]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_order_alone_cannot_change_a_score() {
        let [a, b] = sheets(
            ["kk", "dx", "em", "hf", "nj", "et", "ca", "yz", "sb", "rb"],
            [[MISS, FULL], [FULL, MISS]],
        );
        let mut reordered = a;
        reordered.votes.reverse();
        assert_eq!(compare(a, b), compare(reordered, b));
        let result = compare(a, b).unwrap();
        assert_eq!(result.accepted, [false, false, false]);
        assert_eq!(result.change, [1, -1]);
        assert!(result.calibrated);
    }

    #[test]
    fn every_mark_has_a_separate_label_and_the_example_reconciles() {
        let mut ids = BTreeSet::new();
        let mut net = 0;
        let mut bounds = [0; 2];
        for (_, [a, b]) in examples() {
            assert!(a.ids.into_iter().chain(b.ids).all(|id| ids.insert(id)));
            let r = compare(a, b).unwrap();
            if r.calibrated {
                net += i32::from(r.accepted[2]) - i32::from(r.accepted[1]);
                let mut deltas = r.change;
                deltas.sort();
                bounds[0] += deltas[0];
                bounds[1] += deltas[1];
            }
        }
        assert_eq!((net, bounds), (1, [-1, 1]));
    }

    #[test]
    fn no_partial_alignment_or_shared_labels() {
        let [a, mut b] = examples()[0].1;
        assert!(compare(a, a).is_err());
        b.votes[0].0 = "unknown";
        assert!(compare(a, b).is_err());
        b.votes[0].0 = b.votes[1].0;
        assert!(compare(a, b).is_err());
        b.ids[0] = b.ids[1];
        assert!(compare(a, b).is_err());
    }

    #[test]
    fn a_disclosure_or_wrong_control_excludes_the_whole_case() {
        let results = examples().map(|(_, [a, b])| compare(a, b).unwrap());
        assert_eq!(
            results.each_ref().map(|r| r.calibrated),
            [true, true, true, false, false, false]
        );
        assert_eq!(results[3].change, [1, 1]);
        assert_eq!(results[4].change, [-1, -1]);
        assert!(!results[5].readings[1].controls_match);
        assert!(results[5].accepted[2]);
    }
}
