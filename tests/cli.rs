use std::process::Command;

#[test]
fn the_actual_consumer_distinguishes_bad_syntax_from_a_failing_rule() {
    for (args, status, explanation) in [
        (["88888888", "a & b"], 0, "32 of 32"),
        (["88888888", "b & a & c"], 1, "28 of 32"),
        (["88888888", "a & b &"], 2, "supply a flag"),
        (["8888888g", "a | b"], 2, "eight hexadecimal digits"),
    ] {
        let r = Command::new(env!("CARGO_BIN_EXE_decision-check"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(r.status.code(), Some(status));
        let out = String::from_utf8([r.stdout, r.stderr].concat()).unwrap();
        assert!(out.contains(explanation), "{out}");
    }
}
