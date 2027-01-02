//! Offline diagnostic for three-option work orders. The key is used only
//! after all four ranks are known. No input text appears in the report.
use std::{
    collections::BTreeSet,
    env,
    io::{self, Read},
    process::ExitCode,
};
const LIMIT: usize = 1024 * 1024;
const MAX_ROWS: usize = 1024;
const DEMO: &str = concat!(
    "2\tWhat if the seal is damaged?\tRelease shipment\tAsk a supervisor to inspect the damaged seal\tRecord arrival\tRefer damaged goods to a supervisor.\n",
    "1\tWhich contractor may paint?\tUnion\tApril\tOak\tThis building uses Oak for roofs and Union for paint.\n",
    "3\tShould the depot release the parcel?\tRelease\tKeep the parcel at the depot\tCheck signature\tCheck signature for every handover.\n"
);
const HEADER: &str = "Each line needs six tab-separated fields. Supply the key 1, 2 or 3, question, three choices and original guide.";
fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Credit {
    Sole,
    Pair,
    All,
    Excluded,
}

fn credit(scores: [usize; 3], key: usize, rank: impl Fn(usize, usize) -> usize) -> Credit {
    let [a, b, c] = scores;
    let top = rank(a, rank(b, c));
    if scores[key] != top {
        return Credit::Excluded;
    }
    match scores.iter().filter(|v| **v == top).count() {
        3 => Credit::All,
        2 => Credit::Pair,
        _ => Credit::Sole,
    }
}

struct Row([Credit; 4]);

impl Row {
    fn parse(line: &str) -> Result<Self, &'static str> {
        let mut fields = line.splitn(7, '\t');
        let (Some(key), Some(prompt), Some(a), Some(b), Some(c), Some(guide), None) = (
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
        ) else {
            return Err(HEADER);
        };
        let key = match key {
            "1" => 0,
            "2" => 1,
            "3" => 2,
            _ => return Err(HEADER),
        };
        if [prompt, a, b, c, guide]
            .iter()
            .any(|text| text.chars().any(char::is_control) || words(text).next().is_none())
        {
            return Err("Each text needs an alphanumeric word and no control characters.");
        }
        let choices = [a, b, c];
        let lengths = choices.map(|text| words(text).count());
        let overlap = |source: &str| {
            let source = words(source).collect::<BTreeSet<_>>();
            let scores = choices.map(|text| {
                words(text)
                    .collect::<BTreeSet<_>>()
                    .intersection(&source)
                    .count()
            });
            credit(scores, key, usize::max)
        };
        Ok(Self([
            credit(lengths, key, usize::max),
            credit(lengths, key, usize::min),
            overlap(prompt),
            overlap(guide),
        ]))
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Tally {
    sole: usize,
    tied: usize,
    excluded: usize,
    sixths: usize,
}

impl Tally {
    fn add(&mut self, grade: Credit) {
        self.sixths += match grade {
            Credit::Sole => {
                self.sole += 1;
                6
            }
            Credit::Excluded => {
                self.excluded += 1;
                0
            }
            Credit::All => {
                self.tied += 1;
                2
            }
            Credit::Pair => {
                self.tied += 1;
                3
            }
        };
    }
}

fn batch(bytes: &[u8]) -> Result<Vec<Row>, String> {
    if bytes.is_empty() || bytes.len() > LIMIT {
        return Err("Supply 1 to 1024 rows within one MiB.".into());
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|e| format!("Expected UTF-8. Invalid at byte {}.", e.valid_up_to()))?;
    text.lines()
        .enumerate()
        .map(|(i, line)| {
            if i >= MAX_ROWS {
                return Err("More than 1024 rows. Use a smaller batch.".into());
            }
            Row::parse(line).map_err(|s| format!("Row {}. {s}", i + 1))
        })
        .collect()
}

fn run() -> Result<(), String> {
    let mut buffer = Vec::new();
    let mut args = env::args_os().skip(1);
    let bytes = match (args.next(), args.next()) {
        (Some(arg), None) if arg == "--demo" => DEMO.as_bytes(),
        (None, None) => {
            io::stdin()
                .lock()
                .take((LIMIT + 1) as u64)
                .read_to_end(&mut buffer)
                .map_err(|e| {
                    format!(
                        "Could not read the data ({:?}). Check the local input.",
                        e.kind()
                    )
                })?;
            &buffer
        }
        _ => return Err(format!("Use --demo or supply standard input. {HEADER}")),
    };
    let rows = batch(bytes)?;
    println!(
        "Decisions scored {}. Uniform guessing would average {:.3} correct.",
        rows.len(),
        rows.len() as f64 / 3.0
    );
    println!("Rule / sole / tied / excluded / expected correct");
    for (i, name) in [
        "Longest",
        "Shortest",
        "Question overlap",
        "Original overlap",
    ]
    .iter()
    .enumerate()
    {
        let mut counts = Tally::default();
        for row in &rows {
            counts.add(row.0[i]);
        }
        println!(
            "{name} / {} / {} / {} / {}/6",
            counts.sole, counts.tied, counts.excluded, counts.sixths
        );
    }
    let missed: Vec<_> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.0[..3] == [Credit::Excluded; 3])
        .map(|(i, _)| i + 1)
        .collect();
    println!("Rows where all three rules without the original miss {missed:?}");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("No comparison produced. {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_correct_key_across_three_positions() {
        for n in 0..27 {
            let scores = [n / 9, n / 3 % 3, n % 3];
            for rank in [usize::min, usize::max] {
                let mut tally = Tally::default();
                for k in 0..3 {
                    let mut moved = scores;
                    moved.rotate_left(k);
                    assert_eq!(credit(scores, k, rank), credit(moved, 0, rank));
                    tally.add(credit(scores, k, rank));
                }
                assert_eq!(tally.sixths, 6);
                assert_eq!(tally.sole + tally.tied + tally.excluded, 3);
            }
        }
    }

    #[test]
    fn length_counts_repetition_overlap_does_not() {
        use Credit::*;
        assert_eq!(
            Row::parse("2\tÅngström?\tÅNGSTRÖM\tångström Ångström\tread two words\tOne Ångström")
                .unwrap()
                .0,
            [Excluded, Excluded, Pair, Pair]
        );
        let rows = batch(DEMO.as_bytes()).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[2].0, [Excluded, Excluded, Excluded, Sole]);
        assert_eq!(rows[1].0, [All, All, All, Pair]);
    }

    #[test]
    fn invalid_or_excess_input_yields_no_tally() {
        for data in [
            "",
            "4\ta\tb\tc\td\te",
            "1\ta\t!\tc\td\te",
            "1\ta\tb\tc\td\te\t",
            "3\ta\tb\tc\td",
            "1\ta\tb\tc\td\te\r",
        ] {
            assert!(batch(data.as_bytes()).is_err());
        }
        let line = "1\ta\tb\tc\td\te\r\n";
        assert_eq!(
            batch(line.repeat(MAX_ROWS).as_bytes()).unwrap().len(),
            MAX_ROWS
        );
        assert!(batch(line.repeat(MAX_ROWS + 1).as_bytes()).is_err());
        assert!(batch(&[0xff]).is_err());
        assert!(batch(&vec![b'a'; LIMIT + 1]).is_err());
    }
}
