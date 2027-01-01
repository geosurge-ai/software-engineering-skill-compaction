//! An offline comparison over reachable histories, with an independent state model.
use decision_check::Table;
use std::{env, process::ExitCode};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Event {
    Preview,
    Edit,
    Pause,
    Resume,
    Send,
}
const EVENTS: [Event; 5] = [
    Event::Preview,
    Event::Edit,
    Event::Pause,
    Event::Resume,
    Event::Send,
];
const DEPTH: usize = 5;

#[derive(Clone, Copy)]
struct Model {
    ready: bool,
    open: bool,
}
impl Model {
    const START: Self = Self {
        ready: false,
        open: true,
    };
    fn step(self, action: Event) -> (Self, bool) {
        use Event::*;
        match action {
            Preview => (
                Self {
                    ready: true,
                    ..self
                },
                false,
            ),
            Edit => (
                Self {
                    ready: false,
                    ..self
                },
                false,
            ),
            Pause => (
                Self {
                    open: false,
                    ..self
                },
                false,
            ),
            Resume => (Self { open: true, ..self }, false),
            Send if self.open && self.ready => (
                Self {
                    ready: false,
                    ..self
                },
                true,
            ),
            Send => (self, false),
        }
    }
}

#[derive(Clone, Copy)]
struct Proof {
    revision: usize,
    was_open: bool,
}

#[derive(Clone, Copy)]
struct Desk {
    proof: Option<Proof>,
    revision: usize,
    open: bool,
}
impl Desk {
    const START: Self = Self {
        proof: None,
        revision: 0,
        open: true,
    };

    fn flags(self) -> [bool; 5] {
        [
            self.proof.is_some(),
            self.proof.is_some_and(|p| p.revision == self.revision),
            self.open,
            self.proof.is_some_and(|p| p.was_open),
            self.proof
                .is_some_and(|p| p.revision % 2 == self.revision % 2),
        ]
    }
    fn step(self, action: Event, rule: Table) -> (Self, bool) {
        use Event::*;
        match action {
            Preview => (
                Self {
                    proof: Some(Proof {
                        revision: self.revision,
                        was_open: self.open,
                    }),
                    ..self
                },
                false,
            ),
            Edit => (
                Self {
                    revision: self.revision + 1,
                    ..self
                },
                false,
            ),
            Pause => (
                Self {
                    open: false,
                    ..self
                },
                false,
            ),
            Resume => (Self { open: true, ..self }, false),
            Send if rule.mask() & bit(self.flags()) != 0 => (
                Self {
                    proof: None,
                    ..self
                },
                true,
            ),
            Send => (self, false),
        }
    }
}

fn bit(flags: [bool; 5]) -> u32 {
    1 << flags
        .into_iter()
        .enumerate()
        .fold(0, |row, (i, b)| row | (usize::from(b) << i))
}

#[derive(Debug)]
struct Difference {
    history: Vec<Event>,
    flags: [bool; 5],
    expected: bool,
    actual: bool,
}
impl Difference {
    fn describe(&self) -> String {
        format!(
            "History {:?} reaches {:?} in a–e order. Expected send = {}, observed send = {}. Check the first differing effect.",
            self.history, self.flags, self.expected, self.actual
        )
    }
}

#[derive(Default, Debug)]
struct Coverage {
    histories: usize,
    sends: usize,
    reachable: u32,
    accepted: usize,
}

fn inspect(rule: Table) -> Result<Coverage, Difference> {
    // Breadth first, including legal repetitions such as pausing an idle desk.
    let mut coverage = Coverage::default();
    let mut front = vec![(Model::START, Desk::START, Vec::new())];
    for depth in 1..=DEPTH {
        let mut next = Vec::new();
        for (reference, desk, history) in front {
            for event in EVENTS {
                let (model, want) = reference.step(event);
                let (observed, got) = desk.step(event, rule);
                let mut path = history.clone();
                path.push(event);
                coverage.histories += 1;
                if event == Event::Send {
                    coverage.sends += 1;
                    coverage.reachable |= bit(desk.flags());
                    coverage.accepted += usize::from(want);
                }
                if want != got {
                    return Err(Difference {
                        history: path,
                        flags: desk.flags(),
                        expected: want,
                        actual: got,
                    });
                }
                if depth < DEPTH {
                    next.push((model, observed, path));
                }
            }
        }
        front = next;
    }
    Ok(coverage)
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(text) = args
        .next()
        .and_then(|s| s.into_string().ok())
        .filter(|_| args.next().is_none())
    else {
        eprintln!("Supply exactly one UTF-8 expression for the send decision. No comparison made.");
        return ExitCode::from(2);
    };
    let rule = match Table::rule(&text) {
        Ok(rule) => rule,
        Err(e) => {
            eprintln!("Cannot score the proposed send rule. {e}");
            return ExitCode::from(2);
        }
    };
    match inspect(rule) {
        Ok(c) => {
            println!(
                "Matched {} histories through {DEPTH} events, including {} send requests and {} accepted. Observed {} of 32 possible flag rows.",
                c.histories,
                c.sends,
                c.accepted,
                c.reachable.count_ones()
            );
            ExitCode::SUCCESS
        }
        Err(diff) => {
            eprintln!("{}", diff.describe());
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Event::*;
    #[test]
    fn unreachable_combinations_cannot_distinguish_two_working_programs() {
        let a = Table::rule("a & b & c").unwrap();
        let b = Table::rule("b & c").unwrap();
        let observed = inspect(a).unwrap();
        assert_eq!((observed.histories, observed.sends), (3905, 781));
        assert!(observed.accepted > 0 && observed.accepted < observed.sends);
        assert_ne!(a.mask(), b.mask());
        assert_eq!((a.mask() ^ b.mask()) & observed.reachable, 0);
        assert_eq!(inspect(b).unwrap().reachable, observed.reachable);
    }
    #[test]
    fn shortest_differences_identify_distinct_errors() {
        for (rule, trace, expected) in [
            ("1", vec![Send], false),
            ("0", vec![Preview, Send], true),
            ("a & c", vec![Preview, Edit, Send], false),
            ("a & b & d", vec![Preview, Pause, Send], false),
            ("a & b & c & d", vec![Pause, Preview, Resume, Send], true),
            ("a & c & e", vec![Preview, Edit, Edit, Send], false),
        ] {
            let d = inspect(Table::rule(rule).unwrap()).unwrap_err();
            assert_eq!(d.history, trace);
            assert_eq!((d.expected, d.actual), (expected, !expected));
        }
    }
    #[test]
    fn a_paused_send_keeps_the_proof_but_acceptance_consumes_it() {
        let result = [Preview, Pause, Send, Resume, Send, Send]
            .into_iter()
            .scan(Model::START, |prior, event| {
                let (next, action) = prior.step(event);
                *prior = next;
                Some(action)
            })
            .collect::<Vec<_>>();
        assert_eq!(result, [false, false, false, false, true, false]);
    }
}
