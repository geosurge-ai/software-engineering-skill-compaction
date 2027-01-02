//! Offline check for shared wording. Locations use one-based word numbers.
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    ffi::OsString,
    fs::{self, File},
    io::{self, Read},
    path::Path,
    process::ExitCode,
};

const LIMIT: u64 = 256 * 1024;
struct Text(Vec<String>);

#[derive(Debug)]
enum Failure {
    Usage,
    File(&'static str, io::Error),
    Input(&'static str, &'static str),
}

impl Text {
    fn parse(role: &'static str, data: &[u8]) -> Result<Self, Failure> {
        if data.len() as u64 > LIMIT {
            return Err(Failure::Input(role, "text exceeds 256 KiB"));
        }
        let input =
            std::str::from_utf8(data).map_err(|_| Failure::Input(role, "expected UTF-8"))?;
        let words = input
            .split(|ch: char| !ch.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect::<Vec<_>>();
        if words.len() < 4 {
            return Err(Failure::Input(
                role,
                "fewer than four words cannot supply a denominator",
            ));
        }
        Ok(Self(words))
    }

    fn load(role: &'static str, path: &Path) -> Result<Self, Failure> {
        let fault = |e| Failure::File(role, e);
        let limit = |metadata: fs::Metadata| {
            if !metadata.is_file() || metadata.len() > LIMIT {
                return Err(Failure::Input(
                    role,
                    "expected a regular file of at most 256 KiB",
                ));
            }
            Ok(())
        };
        limit(fs::metadata(path).map_err(fault)?)?;
        let file = File::open(path).map_err(fault)?;
        limit(file.metadata().map_err(fault)?)?;
        let mut bytes = Vec::new();
        file.take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(fault)?;
        Self::parse(role, &bytes)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Match {
    target: usize,
    reference: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct Comparison {
    distinct: usize,
    shared: usize,
    nine: Option<Match>,
}

impl Comparison {
    fn measure(reference: &Text, task: &Text) -> Self {
        let four = task.0.windows(4).collect::<BTreeSet<_>>();
        let shared = reference
            .0
            .windows(4)
            .filter(|s| four.contains(s))
            .collect::<BTreeSet<_>>()
            .len();
        let mut index = BTreeMap::new();
        for (i, seq) in reference.0.windows(9).enumerate() {
            index.entry(seq).or_insert(i + 1);
        }
        let nine = task.0.windows(9).enumerate().find_map(|(i, seq)| {
            index.get(seq).map(|&reference| Match {
                target: i + 1,
                reference,
            })
        });
        Self {
            distinct: four.len(),
            shared,
            nine,
        }
    }

    fn flagged(&self) -> bool {
        self.nine.is_some() || self.shared * 4 >= self.distinct
    }

    fn report(&self, label: &str) {
        let status = if self.flagged() {
            "Inspect"
        } else {
            "Below threshold"
        };
        println!(
            "{label} · {status} · {} of {} distinct four-word sequences shared",
            self.shared, self.distinct
        );
        if let Some(m) = &self.nine {
            println!(
                "Nine words begin at word {} of the task and word {} of the reference.",
                m.target, m.reference
            );
        }
    }
}

const SOURCE:&[u8]=b"If an order receipt is delayed, ask the carrier what arrived before authorising another parcel. Keep the delivery code unchanged.";
const COPIED:&[u8]=b"When this happens, ask the carrier what arrived before authorising another parcel. What should the program do next?";
const PARAPHRASE:&[u8]=b"The shop has no response. Check whether the package was delivered before sending again with the same code.";

fn run(args: &[OsString]) -> Result<ExitCode, Failure> {
    match args {
        [flag] if flag == "--demo" => {
            let source = Text::parse("Example rule", SOURCE)?;
            for (label, prompt) in [("Copied words", COPIED), ("Same idea", PARAPHRASE)] {
                Comparison::measure(&source, &Text::parse(label, prompt)?).report(label);
            }
            Ok(ExitCode::SUCCESS)
        }
        [reference, task] => {
            let reference = Text::load("Reference", Path::new(reference))?;
            let task = Text::load("Work order", Path::new(task))?;
            let result = Comparison::measure(&reference, &task);
            result.report("Work order");
            Ok(if result.flagged() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            })
        }
        _ => Err(Failure::Usage),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).take(3).collect();
    let failure = match run(&args) {
        Ok(status) => return status,
        Err(problem) => problem,
    };
    match failure {
        Failure::Usage => eprintln!(
            "Supply --demo or two local text files, reference first and work order second."
        ),
        Failure::Input(role, msg) => {
            eprintln!("{role} rejected because {msg}. Supply a bounded text snapshot and retry.")
        }
        Failure::File(role, e) => eprintln!(
            "Could not read the {role} snapshot ({:?}). Check that the input is available locally.",
            e.kind()
        ),
    }
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn compare(old: &[u8], new: &[u8]) -> Comparison {
        Comparison::measure(
            &Text::parse("source", old).unwrap(),
            &Text::parse("exercise", new).unwrap(),
        )
    }

    #[test]
    fn report_positions_without_echoing_a_sentence() {
        let copied = compare(SOURCE, COPIED);
        assert!(copied.flagged());
        assert_eq!(
            copied.nine,
            Some(Match {
                target: 4,
                reference: 7
            })
        );
        assert!(!compare(SOURCE, PARAPHRASE).flagged());
    }

    #[test]
    fn threshold_uses_the_targets_distinct_word_sequences() {
        let r = compare(
            b"ONE-two three four one two three four",
            b"one two three four a b c",
        );
        assert_eq!((r.shared, r.distinct, r.flagged()), (1, 4, true));
        assert!(!compare(b"one two three four", b"one two three four a b c d").flagged());
        assert!(compare(b"one two three four a b c d", b"one two three four").flagged());
    }

    #[test]
    fn one_nine_word_run_survives_dilution() {
        let mut task = COPIED.to_vec();
        for i in 0..50 {
            task.extend_from_slice(format!(" {i}").as_bytes())
        }
        let r = compare(SOURCE, &task);
        assert!(r.shared * 4 < r.distinct && r.flagged());
    }

    #[test]
    fn an_unusable_snapshot_cannot_return_a_clean_result() {
        for data in [
            &b"one two three"[..],
            &[0xff],
            &vec![b'a'; LIMIT as usize + 1],
        ] {
            assert!(Text::parse("input", data).is_err());
        }
        assert!(matches!(run(&[]), Err(Failure::Usage)));
        assert!(matches!(
            run(&[".".into(), ".".into()]),
            Err(Failure::Input("Reference", _))
        ));
        let here = OsString::from(file!());
        assert!(run(&[here.clone(), here]).is_ok_and(|s| s == ExitCode::FAILURE));
    }
}
