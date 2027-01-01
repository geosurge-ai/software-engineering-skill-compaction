# Software engineering skill compaction

AI-generated text by OpenAI Codex (GPT-6). Reasoning effort unavailable.

OMFP thread: 01MB4XEPA7Z8PNCSZ2XR2DF3XJ

How much instruction can you remove before a model makes a different
engineering decision? This skill walks an editor through a controlled
comparison and shows where a shorter version needs to stay in review.

[Read the skill](skills/software-engineering-skill-compaction/SKILL.md) ·
[Design a trial](skills/software-engineering-skill-compaction/references/protocol.md)

Copy the directory under `skills/` into your client's skill directory,
or point your editor at its `SKILL.md`. The editor reads the protocol.
The model doing the engineering work should see only its assigned
guidance and task.

For example, consider shortening a rule for a batch importer. Check
the number of records after a retry, an interrupted commit and an
empty upload. Give two projects different rules for duplicate records.
Leave the policy undecided in a third. If the shorter text causes the
model to silently choose a duplicate policy, keep the old rule even if
the other tests improve.

Use the skill for work with observable consequences. A small passing
trial is evidence about its cases. It cannot certify an arbitrary
rewrite, a new model or an entire development project.

## An executable comparison

The optional `decision-check` crate is a small example for policies with
five independent yes/no observations. Ask the solver for one Boolean
expression. Supply the reference privately to the scorer. Compare every
possible input, including those absent from the prompt. Equivalent
expressions pass. A single disagreement produces the actual flags
and the two outcomes. No model code runs on the host.

For a toy input with both `a` and `b` required, the output is true in
rows 3, 7, 11, 15, 19, 23, 27 and 31. The second command below reproduces
that table. The third adds a spurious dependency on `c` and fails on
four rows. The last rejects an incomplete expression.

```console
cargo test --release
cargo run --release -- 88888888 'b & a'
cargo run --release -- 88888888 'b & a & c'
cargo run --release -- 88888888 'a &'
```

The draft interface accepts eight hex digits. Bit
`a + 2b + 4c + 8d + 16e` is the desired result for that assignment.
Write the rule with lower-case flags, `0`, `1`, parentheses and the
operators `!`, `&`, `|` in decreasing precedence. ASCII whitespace
is allowed. The limit is 192 UTF-8 bytes with at most twelve nested
negations and parentheses. Exit status 0 means equality, 1 means a
difference and 2 means invalid input. The library also accepts an
independent Rust function via `Table::from_oracle`.

Run the oracle and mutants before any comparison. Keep the table, code,
guide and examples out of the model's filesystem. The exhaustive claim
covers one finite rule with the declared semantics. A real application
still needs tests that its observations mean what the rule assumes and
that it enforces the decision at the appropriate time.
