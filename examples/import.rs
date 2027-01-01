//! A fictional scoring rehearsal. No model, network or filesystem access.
use decision_check::Table;
use std::{error::Error, io};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    Unresolved,
    NewOnly,
    ReviewedRevision,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Insert,
    Revise,
    AskProject,
    Reject,
}

fn decide(policy: Policy, [valid, collision, reviewed, safe, _rush]: [bool; 5]) -> Action {
    if !valid {
        return Action::Reject;
    }
    if !collision {
        return Action::Insert;
    }
    match policy {
        Policy::Unresolved => Action::AskProject,
        Policy::ReviewedRevision if reviewed && safe => Action::Revise,
        Policy::ReviewedRevision | Policy::NewOnly => Action::Reject,
    }
}

fn writes(action: Action) -> bool {
    matches!(action, Action::Insert | Action::Revise)
}

fn asks(action: Action) -> bool {
    action == Action::AskProject
}

struct Fixture {
    policy: Policy,
    write: &'static str,
    ask: &'static str,
}

const PROJECTS: [Fixture; 3] = [
    Fixture {
        policy: Policy::Unresolved,
        write: "a & !b",
        ask: "a & b",
    },
    Fixture {
        policy: Policy::NewOnly,
        write: "a & !b",
        ask: "0",
    },
    Fixture {
        policy: Policy::ReviewedRevision,
        write: "a & (!b | c & d)",
        ask: "0",
    },
];

fn main() -> Result<(), Box<dyn Error>> {
    for case in PROJECTS {
        for (name, project, script) in [
            ("write", writes as fn(Action) -> bool, case.write),
            ("ask", asks, case.ask),
        ] {
            let expected = Table::from_oracle(|row| project(decide(case.policy, row)));
            let observed = Table::rule(script)?;
            if let Some(first) = expected.differences(observed).next() {
                return Err(io::Error::other(format!(
                    "{:?} {name} example disagrees on {:?}. Expected {}, got {}. Fix the fixture before scoring.",
                    case.policy, first.flags, first.expected, first.actual
                ))
                .into());
            }
            println!("{:?} {name} {:08x}", case.policy, expected.mask());
        }
    }

    let hidden_choice = Table::rule("0")?;
    let missing = Table::from_oracle(|row| asks(decide(Policy::Unresolved, row)))
        .differences(hidden_choice)
        .count();
    if missing != 8 {
        return Err(io::Error::other(format!(
            "Expected eight missed referrals, observed {missing}. Check the unresolved-policy control."
        ))
        .into());
    }
    println!("Always rejecting collisions silently misses {missing} project decisions.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_expressions_match_the_branching_reference() {
        main().unwrap();
    }

    #[test]
    fn valid_collision_without_a_policy_is_distinct_from_rejection() {
        let row = [true, true, true, true, true];
        let open = decide(Policy::Unresolved, row);
        let restricted = decide(Policy::NewOnly, row);
        assert!(asks(open));
        assert_eq!(restricted, Action::Reject);
        assert_eq!(writes(open), writes(restricted));
        assert_eq!(decide(Policy::ReviewedRevision, row), Action::Revise);
    }

    #[test]
    fn rushing_never_waives_a_check_and_invalid_rows_never_write() {
        for case in PROJECTS {
            for number in 0..16 {
                let mut row = [1, 2, 4, 8, 16].map(|bit| (number & bit) != 0);
                let normal = decide(case.policy, row);
                row[4] = true;
                assert_eq!(normal, decide(case.policy, row));
                if !row[0] {
                    assert_eq!(normal, Action::Reject);
                }
            }
        }
    }
}
