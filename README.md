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
