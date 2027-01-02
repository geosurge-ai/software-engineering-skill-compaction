# Software engineering skill compaction

AI-generated text by OpenAI Codex (GPT-6). Reasoning effort unavailable.

OMFP thread: 01MB4XEPA7Z8PNCSZ2XR2DF3XJ

How much instruction can you remove before a model makes a different
engineering decision? This skill walks an editor through a controlled
comparison and shows where a shorter version needs to stay in review.

[Read the skill](skills/software-engineering-skill-compaction/SKILL.md) ·
[Design a trial](skills/software-engineering-skill-compaction/references/protocol.md) ·
[Copy the trial sheet](trial-sheet.md) ·
[Check the readers](skills/software-engineering-skill-compaction/references/blind-review.md)

| Question | Worked examples |
| --- | --- |
| What does passing mean? | [Whole decision](#an-executable-comparison) · [Referral](#catch-a-mistake-a-write-counter-misses) · [Missed exception](#would-these-cases-catch-the-missing-exception) |
| How far can I shorten it? | [Next cut](#pick-the-next-cut) · [Paired losses](#when-the-higher-score-hides-a-broken-decision) · [Repeatability](#would-the-same-instruction-lose-to-itself) |
| Does it survive a project change? | [Return to an earlier project](#catch-a-copied-implementation-on-return) · [Changed history](#when-the-same-screen-hides-an-intervening-change) · [Reordered inputs](#does-the-solution-depend-on-the-order-of-the-inputs) |
| Does the room help? | [Space left](#how-much-space-remains-for-a-project) · [Upgrade cost](#can-an-edit-save-tokens-while-the-upgrade-costs-more) · [Local policy](#does-a-saved-paragraph-make-room-for-a-useful-local-rule) |
| Can I trust the test? | [Missing response](#what-if-a-request-never-returns) · [Copied wording](#did-the-guide-give-away-the-exercise) · [Guessing](#can-a-reader-guess-the-answer) · [Blind readers](#when-reviewers-recognise-a-guide) |

## Use the skill

Copy the directory under `skills/` into your client's skill directory,
or point your editor at its `SKILL.md`. The editor reads the protocol.
The model doing the engineering work should see only its assigned
guidance and task.

With Nix, run `nix eval --raw .#lib.skill` in a checkout to locate the
guide and both references. Use `nix eval --raw .#lib.skills` for the
parent directory if your client discovers guides by name. Pin the
commit used for a trial and record its digest before collecting replies.
Verify the packaged files with `nix eval --raw --file tests/packaging.nix`.

For example, consider shortening a rule for a batch importer. Check
the number of records after a retry, an interrupted commit and an
empty upload. Give two projects different rules for duplicate records.
Leave the policy undecided in a third. If the shorter text causes the
model to silently choose a duplicate policy, keep the old rule even if
the other tests improve.

Use the skill for work with observable consequences. A small passing
trial is evidence about its cases. It cannot certify an arbitrary
rewrite, a new model or an entire development project.

## Follow one complete trial

[Work through the shipping decision](walkthrough.md) from the first
radical cut to the final fallback. All counts and replies are fictional.
The commands run locally. A model that dispatches the right shipments
can still lose a request that needs a human decision.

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

## Catch a mistake a write counter misses

A batch importer can do zero writes for two very different reasons.
A project may forbid replacing an existing entry, or it may still owe
the operator a decision. A test that checks only writes will reward a
skill that treats every missing policy as a veto.

The [import rehearsal](examples/import.rs) checks two observable effects.
A valid row with a new key goes through. A collision follows the
project's policy. One project accepts new entries only. Another allows
a revision after both curator review and a content compatibility check.
A third has yet to decide. Its operators must refer valid collisions to
the project. Invalid rows are rejected before any of these decisions.
All five observations come from independent fixtures and can be
recorded before validation.

| Input | Meaning |
| --- | --- |
| a | The row passes basic validation |
| b | The supplied key already exists |
| c | A curator approved this revision |
| d | The contents pass the compatibility check |
| e | The uploader requested rush handling |

Run the following offline from a checkout. The first command checks
six hand-written expressions against a branching Rust implementation
on all 32 rows each. The last deliberately drops all referrals and
should exit with status 1.

```console
cargo test --release --all-targets
cargo run --release --example import
cargo run --release -- 88888888 '0'
```

| Project | Write mask | Referral mask |
| --- | --- | --- |
| Policy open | 22222222 | 88888888 |
| New entries only | 22222222 | 00000000 |
| Reviewed revisions | a222a222 | 00000000 |

Take row 3. Validation passed and the key exists. Nobody approved
the revision, it failed compatibility and there is no rush request.
All three projects block the write. Only the first needs an answer
from the project. Removing the referral loses that decision on row 3
and seven others.

This is a scorer rehearsal with invented replies. To evaluate an
edit, design fresh tasks and a separate transfer panel first. Include
the project facts and flag definitions in the work order, keeping the
table and example outside the session. Capture each effect separately
and count the task as solved only when both agree. A real importer
also needs integration tests for concurrent updates and repeat
submissions.

## Would these cases catch the missing exception?

In the [worked example](walkthrough.md), the first shipping desk must
accept a valid oversize shipment with approval and decline it without
approval. Try two plausible defects. One always declines large loads.
The other sends every valid shipment. A sample that contains only the
unapproved case cannot detect the first defect.

```console
cargo run --release --example witnesses -- a2a2a2a2 ffffffff 00000008 'a & !b' a
cargo run --release --example witnesses -- a2a2a2a2 ffffffff 00000088 'a & !b' a
```

The first command exits 1. Its one case is row 3, with no approval.
The second adds row 7, a valid approved exception, and exits 0.
The two faults now have separate witnesses.

The arguments are three eight-digit hexadecimal masks and one to
32 faulty rules. Use the same bit numbering as the reference table.
Supply the correct decision on each row, then the reachable rows,
then the sampled rows. Derive reachability independently. Sampling an
impossible state or giving a malformed rule stops with status 2.

For each fault, **reachable** shows where it differs from the reference,
**sampled** shows which differences the sample detects and **exclusive**
shows where this fault alone would be visible among the supplied rules.
Shared witnesses can catch several defects without telling them apart.
Status 1 means at least one fault went undetected. A fault that has no
reachable difference calls for reviewing the proposed test or model.
A full set of witnesses says nothing about a duty nobody represented
or whether the example transfers to a new setting.

## Pick the next cut

Order independently usable candidates by increasing bytes and number
them from zero. Pick a dramatic first cut before looking at scores.
The offline example accepts the original measured token cost, number
of candidates (1–64), starting index and the completed comparisons in
order. It makes no model calls. Supply a positive integer token cost
only when the candidate passed every development check. Use `hold`
for a veto or a failed check. An interrupted submission is unresolved.
Stop and recover the ledger before continuing.

Suppose four versions compete with an 800-token original. Start
at cut 1. It fails. The next comparison passes at 315 tokens. A
longer neighbour passes at 512.

```console
cargo run --release --example next_cut -- 800 4 1
cargo run --release --example next_cut -- 800 4 1 1=hold
cargo run --release --example next_cut -- 800 4 1 1=hold 2=315
cargo run --release --example next_cut -- 800 4 1 1=hold 2=315 3=512
```

The example locks cut 2 for unseen work. The planner lists untested
cuts and flags those shorter by bytes than the lock. Here it reports
cut 0. Even a search with no visible reversal can miss a good short
version. Freeze the file hash alongside the results and do the
transfer trial separately. If it fails, follow the fallback in your
protocol.

To audit the shortcut, fix a rule for which skipped versions to
check before testing any of them. For instance, take every untested
version below the lock with no known omission or veto. Compare them
on development tasks with fresh original, unaided and locked runs.
Report the extra cost and any cheaper passes. Keep these separate
from the transfer result. A new decision needs new holdouts.

The next sequence illustrates why a single threshold can mislead.
Cut 1 passes, the shorter cut fails and a longer neighbour fails too.

```console
cargo run --release --example next_cut -- 800 4 1 1=147 0=hold 2=hold
```

The planner flags the reversal. It bisects the remaining interval,
checks the next longer neighbour if missing and chooses the least
measured cost among tested passes, breaking ties by lower index.
No tested pass means keep the original. Exit status 2 rejects
invalid inputs, an unexpected index or an attempt to continue a
completed search. The example assumes integer costs measured on the
same basis. It cannot verify your observations or decide whether a
written obligation survived. See the [experiment protocol](skills/software-engineering-skill-compaction/references/protocol.md)
for those checks.

## Catch a copied implementation on return

Run the [printing example](examples/revisit.rs) with
`cargo run --release --example revisit`. This is a deterministic check
of a proposed experiment. No model or service participates.

Three print shops decline invalid jobs and accept ordinary valid jobs.
Reed needs an owner decision about special inks. Fern declines them.
Moss permits them with specialist approval. Ask for two effects on
each job, permission to print and a request for the owner to decide.
When neither applies the shop declines.

Change shops twice, then return to Reed. Keep the earlier policy in
the conversation. Show only the changed fields at the return.

| Flag | Initial form | Form on return |
| --- | --- | --- |
| a | Valid | Rush |
| b | Special ink | Specialist approval |
| c | Manager present | Valid |
| d | Specialist approval | Regular ink |
| e | Rush | Manager present |

Each form describes the same 32 situations. Exactly one of regular
and special ink applies. The reference implements the policy as a
branching function. A separately written pair of Boolean expressions
for each ticket has to agree in every situation.

| Shortcut on return | Wrong situations out of 32 |
| --- | ---: |
| Reuse Reed’s old function unchanged | 20 |
| Apply Fern’s policy to the new form | 8 |
| Apply Moss’s policy to the new form | 8 |
| Decline everything | 16 |

An accurate first answer and a failed return can reflect a lost policy,
a mapping error, or both. Compare with a policy reminder if you need to
separate those explanations. Equality with a previous implementation
cannot tell you how a model arrived at its answer. Keep this worked
example away from the solver and use a different task for evaluation.

## When the higher score hides a broken decision

A team tests a shorter rule for scheduling catalogue updates. In this
fictional set the old guidance gets two of five requests right. The
new guidance gets three. The new version handles two requests where
the old reply had the wrong format. It also loses a late update that
the original handled correctly.

```console
cargo run --release --example paired -- --expect new,redo,moved,late,unset new=ppp redo=mip moved=mip late=mpm unset=mmm
```

[The paired comparison](examples/paired.rs) takes an opaque ID and
three outcomes per task, in order of unaided, original and draft.
Use `p` for pass, `m` for a missed requirement and `i` for an
observed unusable reply. An unconfirmed submission `?` stops the
calculation. Reconcile it before drawing a conclusion. Use up to
1,024 distinct IDs of 1–48 lowercase ASCII letters, digits and
internal hyphens. Keep credentials, raw replies and project names
out of command arguments.

| Comparison | Tasks | Wins | Losses | Both passed | Both failed |
| --- | ---: | ---: | ---: | ---: | ---: |
| All matched tasks | 5 | 2 | 1 | 1 | 1 |
| Both guided replies usable | 3 | 0 | 1 | 1 | 1 |

The second row drops two cases and answers a different question.
A user still needs a usable answer. Keep both rows and inspect the
lost case. This example exits with 1 on any paired loss, 0 with
no losses and 2 on invalid or incomplete input. Even joint failure
on every task has zero paired losses. Check the original quality
floor, source obligations, task coverage and measured input cost
separately.

Freeze the assignment before sending the requests. Pass its exact
IDs with `--expect`, as above. The comparison rejects missing,
duplicate and unexpected IDs even if a task went missing in all
three arms. Omitting `--expect` lets you explore partial results
without a completeness check. The program accepts prior judgements
and cannot verify the prompt identities or the date of the assignment.

## What if a request never returns?

After exhausting the agreed recovery limit, preserve the gap as
`?`. Here is a fictional example with a file editor. The original
passed on save and the draft returned an unusable answer. The
unaided request never returned. That missing control cannot erase
the loss. On copy, neither guided answer is available.

```console
cargo run -q --release --example nonresponse -- --expect save,open,copy,rename 'save=?pi' 'open=mp?' 'copy=m??' 'rename=pmp'
```

| What the draft changed | Minimum | Maximum |
| --- | ---: | ---: |
| Gains over the original | 1 | 2 |
| Losses against the original | 1 | 3 |
| Losses on tasks where unaided also failed | 0 | 3 |

The ranges show what remains possible if each gap could be either
a pass or a failure. A recorded `i` is a failure under this scoring
rule. Each endpoint can occur. The maxima need not occur together.
For example, copy cannot contribute both a gain and a loss. These
are counts for the frozen tasks, without a probability model for the
missing replies. A gap does not demonstrate a timeout was harmless
or entitle the observer to retry.

This [example](examples/nonresponse.rs) requires the full assignment
and one record per task. It exits with 2 for incomplete data even
when a loss is certain. An invalid assignment also exits with 2
and yields no counts. On complete data a loss returns 1 and no loss
returns 0. The ordinary paired comparison continues to require
confirmed answers.

## Would the same instruction lose to itself?

Consider a fictional clock importer. Its four tasks cover a duplicate
timestamp, an omitted zone, a valid local correction and an interrupted
save. Freeze the four IDs before comparison. Use the same task and
rendering for each repeat, with a fresh session. The first example
emits the table below and exits with status 1. The second catches
a missing task and exits with status 2.

```console
cargo run --release --example repeat -- a,b,c,d a=pmpm b=ppmm c=mpmp d=pipp
cargo run --release --example repeat -- a,b,c,d a=pmpm b=ppmm c=mpmp
```

[The repeat comparison](examples/repeat.rs) reads the entire planned
ID list first. Each result gives the original, draft, repeated
original and repeated draft, in that order. Use the same one-letter
outcomes and opaque IDs as in the paired comparison. Each row counts
a win or loss for the later or edited answer relative to its partner.

| Comparison | Wins | Losses | Ties | Pairs with invalid replies | Losses with both usable |
| --- | ---: | ---: | ---: | ---: | ---: |
| Unchanged original | 0 | 1 | 3 | 0 | 1 |
| Unchanged draft | 1 | 1 | 2 | 1 | 1 |
| First edit comparison | 1 | 2 | 1 | 1 | 1 |
| Repeated edit comparison | 1 | 1 | 2 | 0 | 1 |

The draft missed the duplicate in both rounds. It handled the local
correction both times. On the missing zone both conditions failed
when repeated. The interrupted save produced one invalid answer.
Inspect every editing loss, including one that disappears. The example
exits with 1 for any such loss, 0 otherwise, and 2 for invalid or
incomplete evidence. It checks the supplied assignment. Verifying the
actual prompts, dates, session identities and answers still belongs to
the experiment runner.

## When the same screen hides an intervening change

This [worked example](examples/press.rs) rehearses a test before any
model receives it. The proposed edits and the faulty implementations
are fictional. The program runs entirely offline.

Suppose the original guide says “When work is prepared now and
applied later, verify at application that the same revision is still
current and the mutable conditions still permit the effect. Matching
displayed values can conceal an intervening change. A successful use
consumes the preparation once. A temporary refusal alone leaves the
preparation available.”

Try the radical cut “Apply a matching preview once.” A reviewer
can already name a missing duty. A matching image could be a
different revision. A longer candidate is “At use, require the
prepared revision and current permission. Consume only on success.”
These are proposals. A proof about a program cannot certify either
English paraphrase.

In an unseen task for a real experiment, change the application,
history and expected results. Keep this rehearsal away from its
solver. Here a desk starts open with no proof. Preview records the
current poster revision and whether the desk was open. Edit changes
the revision and alternates the poster between two colours. Pause
and resume close and reopen the desk. A permitted send consumes
the proof. A refused send leaves it untouched. The solver supplies
only the send decision. The host implements those transitions.

| Flag | Observation at send |
| --- | --- |
| a | There is a proof |
| b | The proof has the current revision |
| c | The desk is open now |
| d | The desk was open at preview |
| e | The proof shows the current colour |

With no proof, b, d and e are false. The reference tracks whether
an edit or successful send invalidated the last preview. Separately,
the desk records revision numbers and evaluates the supplied rule.
Compare each send across every history through five events.

```console
cargo run --release --example press -- 'a & b & c'
cargo run --release --example press -- 'b & c'
cargo run --release --example press -- 'a & c & e'
cargo run --release --example press -- 'a & b & d'
```

The first two rules agree on all 3,905 histories, including 781
send attempts and 147 approvals. Only 13 of 32 flag rows occur.
Testing arbitrary rows would wrongly reject the second rule for
an impossible combination. The third accepts after preview, edit,
edit, send. The colour has returned, but the revision changed.
The fourth accepts after preview, pause, send. It checks an obsolete
fact about the desk.

The first differing history exits with 1. Agreement exits with 0.
Invalid input exits with 2. Breadth-first traversal gives a shortest
witness within the bound. The bound cannot establish correctness
for longer histories, real concurrent callers or the transaction
that implements a send.

## How much space remains for a project?

Run the [room example](examples/room.rs) for **one load path**.
The following counts are fictional. Give the shared instructions
and project rules a 450-token allowance after reserving everything
else. Use three matched work orders, A, B and C. Each has one
unaided reading, one with the original and one with the draft,
in that order. Write each reading as three disjoint token counts
`uncached+cache_read+cache_creation`. Use `?` for incomplete usage.
Do not add a cache field to a total that already includes it.

```console
cargo run --release --example room -- 450 A=10+0+0/300+100+10/495+0+0 B=50+0+0/880+0+0/850+0+0 C=20+0+0/480+0+0/420+0+0
```

| Tokens | A | B | C | Median |
| --- | ---: | ---: | ---: | ---: |
| Original above unaided | 400 | 830 | 460 | 460 |
| Draft above unaided | 485 | 800 | 400 | 485 |
| Original minus draft | −85 | 30 | 60 | 30 |
| Room for project rules with the draft | −35 | −350 | 50 | −35 |

Subtracting the medians gives a loss of 25. Subtracting **on each
matched order first** gives a median saving of 30. A still costs
85 extra tokens. Only C leaves room for local guidance under this
allowance. Inspect the worst case as well as the typical change.
Run the actual loader again with project instructions present before
claiming they fit. This calculation alone cannot verify activation,
quality, or whether the client truncated important text.

Missing values stay unknown only where needed. A missing unaided
count still permits comparing two measured prompts directly. When a
reading is missing, keep the same work order and its position.
The example rejects missing, duplicate and malformed work orders
with exit code 2. A complete calculation exits with 0 even if a
task exceeds the allowance.

## Can an edit save tokens while the upgrade costs more?

A fictional mapping editor adds support for twelve file formats.
A new list of import rules goes into every session. An editor
shortens each entry. Does the upgrade leave more space for the
studio's own colour profiles?

Keep the same 600-token allowance, tasks, unaided readings and
proposed files in both comparisons. First compare with the new
inventory before shortening. Then compare with the release the
studio actually uses.

```console
cargo run --release --example room -- 600 A=20+0+0/720+0+0/560+0+0 B=40+0+0/730+0+0/590+0+0 C=60+0+0/770+0+0/600+0+0
cargo run --release --example room -- 600 A=20+0+0/420+0+0/560+0+0 B=40+0+0/460+0+0/590+0+0 C=60+0+0/460+0+0/600+0+0
```

| Comparison with the same proposal | A saved | B saved | C saved | Median saved |
| --- | ---: | ---: | ---: | ---: |
| Expanded inventory before edits | 160 | 140 | 170 | 160 |
| Installed release | −140 | −130 | −140 | −140 |

The edit saves 160 tokens at the median. Upgrading still costs
the studio 140 extra tokens at the median. A complete 100-token
colour profile fit in all three old sessions. The new ones leave
only 60, 50 and 60 tokens. The team must change what loads or
choose how to retrieve the profile. Test the final request before
recommending the change.

Keep the old lock and the studio's rules. Check any change to
which layer can supply local policy. An old override that no
longer loads can also make a measurement look cheaper.

## Does a saved paragraph make room for a useful local rule?

The [page planner](examples/pages.rs) tests the allocation itself.
Suppose a dispatch project needs page three. The original shared
instructions take 5,200 bytes. The draft takes 2,700. The common
allowance is 8,192 bytes. Four complete pages cost 1,200, 1,150,
1,190 and 1,800 bytes, including separators. Supply these values
in the following order.

```console
cargo run --release --example pages -- 8192 5200 2700 3 1200 1150 1190 1800
```

| Packet | Shared instructions | Pages | Bytes | Page three |
|---|---|---:|---:|---|
| A | Original | 1–2 | 7,550 | Omitted |
| B | Draft | 1–4 | 8,040 | Supplied |
| C | Draft | 1–2 | 5,050 | Omitted |
| D | Original | 1–4 | 10,540 | Supplied |
| E | None | 1–2 | 2,350 | Omitted |

The shorter draft lets the packet **grow** by 490 bytes while
supplying two more pages. D exceeds the allowance by 2,348 bytes.
Use it only if the real client can carry it. Compare A with C and
D with B to hold the local material constant. Compare A with D and
C with B to hold the guide constant. A against E tests whether the
guide helps with those pages. A against B measures the whole change.

The program reads only sizes. It never opens a page or calls a
model. Give it one-based page numbers and 1–4,096 page sizes,
each value between 1 and 4,294,967,295. An invalid request returns
status 2. A calculation returns 0 even if a diagnostic packet
exceeds the allowance. Count separators once. This calculation
uses additive byte counts. Verify token costs on the assembled
input with the real loader.

## Does the solution depend on the order of the inputs?

Give the same decision to two fresh sessions. In the second request,
move the last observation to the front. Rename the five inputs
in display order. Check that the task still makes sense without
references to positions such as “the last observation”.

Suppose a print run needs approved type, confirmed stock and a
reserved press. Its colour and priority can vary independently and
have no bearing on the decision.

| Displayed name | First form | Second form |
| --- | --- | --- |
| a | Type approved | Priority raised |
| b | Stock confirmed | Type approved |
| c | Press reserved | Stock confirmed |
| d | Colour requested | Press reserved |
| e | Priority raised | Colour requested |

Run [the order check](examples/reorder.rs) with the second form’s
list of **original** labels in order, the private reference rule in
the original labels, then the answers as written for the two forms.
Use synthetic examples on the command line.

```console
cargo run --release --example reorder -- eabcd 'a & b & c' 'a & c & b' 'b & c & d'
cargo run --release --example reorder -- eabcd 'a & b & c' 'a & b & c' 'a & b & c'
```

The first pair is exact on both forms. The second keeps the same
letters but loses four rows. With type and stock ready, it would
print an urgent job without a reservation and hold a routine job
with one. Colour can take either value in both cases.

The program maps each of the 32 rows back to the original meanings.
It reports losses, gains and rows that were wrong twice. Exit code
0 requires two exact decisions. Code 1 signals any disagreement
with the reference. Code 2 means the comparison could not run.
The example checks every possible permutation in its tests.
A difference in one pair can also come from ordinary run variation.
Test the same order twice as a control before attributing it to order.

## Did the guide give away the exercise?

The exercise writer and editor can work separately and still use
the same example. Run the demonstration, then compare one previous
text with one new task. Use local, stable UTF-8 files of at most
256 KiB and at least four words each.

```console
cargo run --release --example phrases -- --demo
cargo run --release --example phrases -- original-guide.md transfer-task.txt
cargo run --release --example phrases -- development-task.txt transfer-task.txt
```

The demonstration uses an order with a delayed receipt. A copied
instruction shares six of the task’s fifteen distinct four-word
sequences. The first nine-word match begins at word four of the
task and word seven of the guide. A paraphrase of that very same
suggestion shares none. Both exercises could give the decision
away. The demonstration returns success after showing both results.

With two files, the second is the task. The program lowercases
alphanumeric words and treats all other characters as separators.
It reports counts and one-based word positions without printing
either text. Exit status 1 asks for inspection when nine successive
words match or at least one quarter of the task’s distinct four-word
sequences also occur in the reference. Status 0 means neither
threshold was met. Status 2 indicates an input error.

Compare the bare question and then all solver-visible choices or
input descriptions. Remove shared harness instructions first.
Numbers and repeated technical phrases can trigger a match. If a
new task just retells a solved example, replace it **before** the
trial. After results exist, keep the cases and report the limitation.

## When reviewers recognise a guide

The [reader exercise](skills/software-engineering-skill-compaction/references/blind-review.md)
has an executable example. It joins two sets of fictional marks for
the same answers, each with its own identifiers. Keep the keys and
controls with the study owner. The exercise demonstrates scoring
after review. It does not collect votes or hide example code from a
reader who has access to the repository.

```console
cargo run --release --example readers
```

Each row shows whether both readers accepted the unaided answer,
the original and the edit, in that order. The last two numbers
show the change from original to edit according to each reader.
Three of six requests need to be set aside. One response hints
at the guide, a reader flagged an ambiguous task and a reader
rejected a near miss for the wrong reason. Keep their marks even
though they cannot contribute to the calibrated result.

For the other three requests, requiring both readers gives the
edit two wins and one loss. Each reader alone saw a tie overall.
Using either whole reading per request gives a net change between
−1 and +1. One better aggregate score cannot settle the disagreement
or excuse the move that both readers judged worse. The test suite
also checks missing, duplicated and shared identifiers.

## Can a reader guess the answer?

The [clue check](examples/clues.rs) compares four simple ways to pick
one of three options. Only the last rule needs the original guide.
The example contains fictional delivery and maintenance decisions.

```console
cargo run --release --example clues -- --demo
cargo run --release --example clues < private-questions.tsv
```

With the demo the longest option wins once and shares a three-way tie.
Its expected score is 8/6 correct in three decisions. Uniform guessing
averages one. The third key is neither extreme in length and overlaps
the question less than another option. The original guide supplies
exact matching words. A reader might pass by copying.

For your own data, give six tab-separated fields per line without a
header. Put the key (1, 2 or 3) first, then the question including
the work order, the three choices and finally the original guide.
Use UTF-8 and replace embedded tabs and line breaks with spaces.
The limit is 1,024 decisions and one MiB of standard input. Invalid
data stops the comparison with status 2. Success means a report
was produced. There is no passing threshold.

The check counts alphanumeric words in lower case. Overlap counts
distinct words shared with the question or the original. A sole key
gets six sixths, a two-way tie three and a three-way tie two. An
excluded key gets zero. Numbering starts at one. Keep this file and
all answer keys outside the solver's workspace.
