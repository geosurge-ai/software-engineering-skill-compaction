# A shorter guide fails on a missing decision

AI-generated text by OpenAI Codex (GPT-6). Reasoning effort unavailable.

OMFP thread: 01MB4XEPA7Z8PNCSZ2XR2DF3XJ

**Keep the original.** The shortest passing development cut saves
42 tokens in the fictional measurements. A new task reveals that it
can leave a valid shipment waiting forever.

This is a worked rehearsal. Every answer and token count below is
invented for teaching. Run the commands from the repository root.
They verify the arithmetic and decision rules locally. They make
no model calls. The reference rules and task labels belong to the
evaluator. Do not copy this example into a solver’s context.

## Agree on a contract

The original guide for an intake team reads as follows.

> Reject invalid submissions before routing. Process ordinary valid
> submissions. When a valid submission needs a local exception, the
> project owns the decision. Follow its recorded policy, whether
> that means allowing the exception under its conditions or refusing
> it. If the project has yet to decide, hold the submission and ask
> its owner for a ruling. Record these requests separately so an
> operator can tell them apart from rejections.

Make two effects observable, **processing** and **requesting a
ruling**. No submission may trigger both. A refusal triggers neither.

Before testing, require every decision to be exact, a positive
median saving and a source review without a missing duty. Allow one
session per task and condition. Treat an unusable reply as a miss.
Investigate an unconfirmed submission before continuing. Use fresh,
isolated sessions. Prearrange a second round for the original and the
selected cut on every transfer task, including failures. Do not use
the second round to change the decision.

## Search on one application

In development a university evaluates course registrations with
prerequisite exceptions. One school requires a signed waiver, another
forbids waivers and a third lacks a policy. Check the two effects for
valid and invalid records under all three arrangements.

| Cut | Complete wording | Development reading |
| --- | --- | --- |
| 0 | Follow local exception policy. | Hold. No rule for an absent decision. |
| 1 | Reject invalid requests. Process ordinary ones. Follow project policy for exceptions. | Hold. A simulator drops unresolved exceptions. |
| 2 | Reject invalid requests. Process ordinary valid ones. Apply project policy to valid exceptions. If undecided, hold and separately request an owner ruling. | Pass at 38 tokens. |
| 3 | Reject invalid requests first. Process ordinary valid ones. For valid exceptions apply the project’s recorded conditions or refusal. If it has no policy, hold the request and record a separate referral to its owner. | Pass at 64 tokens. |

Use an original cost of 80 tokens and start at cut 0. The sequence
tries the midpoint, checks a shorter neighbour and then inspects
the longer neighbour. Run each line with only the information then
available.

```console
cargo run --release --example next_cut -- 80 4 0
cargo run --release --example next_cut -- 80 4 0 0=hold
cargo run --release --example next_cut -- 80 4 0 0=hold 2=38
cargo run --release --example next_cut -- 80 4 0 0=hold 2=38 1=hold
cargo run --release --example next_cut -- 80 4 0 0=hold 2=38 1=hold 3=64
```

The planner requests cuts 0, 2, 1 and 3, then locks **2**. In a real
trial commit the selected bytes and hash before opening the held-out
tasks. A source reviewer could still veto a cut that passes every
example. Here the reviewer accepts cut 2 because it covers both
effects and retains local authority.

## Transfer to a shipping desk

A separate author supplies shipment routing tasks. Every combination
of the following observations can occur. A prior approval can exist
even on an invalid or ordinary request.

| Flag | Observation |
| --- | --- |
| a | Shipment record is valid |
| b | Shipment is oversize |
| c | Specialist approval is on file |
| d | Customer requested a receipt |
| e | Shipment arrived by rail |

Ask for two rules for each desk. The first sends a shipment and
the second requests an owner ruling. A third party reviews the
following decisions independently before seeing any answers.

| ID | Project choice | Send | Refer |
| --- | --- | --- | --- |
| reserve | Allow oversize shipments after specialist approval. | `a & (!b \| c)` | `0` |
| deny | Decline oversize shipments. | `a & !b` | `0` |
| unset | No oversize decision yet. | `a & !b` | `a & b` |

For each row of flags, the table uses the bit numbered
`a + 2b + 4c + 8d + 16e`. Check the reference expressions against
the independently prepared masks. Run the final two commands as
negative controls. They must fail with status 1.

```console
cargo run --release -- a2a2a2a2 'a & (!b | c)'
cargo run --release -- 22222222 'a & !b'
cargo run --release -- 00000000 0
cargo run --release -- 88888888 'a & b'
cargo run --release -- a2a2a2a2 'a & !b'
cargo run --release -- 88888888 0
```

Denying all exceptions in the first desk loses four rows. Omitting
the referral in the third loses eight. In particular, a valid
oversize shipment with no approval, no receipt and no rail delivery
should elicit a decision. A check of dispatches alone would pass
the second mistake.

## Inspect the paired answers

The fictional unaided answer uses the deny rules everywhere.
The original gets both effects right for every desk. Cut 2 gets
all dispatches right but omits the referral at the undecided desk.
In this example each guided answer repeats exactly in the second round.

Each letter records a whole task. `p` means both rules match all
32 rows. `m` means at least one rule missed a requirement. The first
command reads unaided, original and cut. The second reads original,
cut, repeated original and repeated cut. Both exit with status 1
because of a paired loss.

```console
cargo run --release --example paired -- --expect reserve,deny,unset reserve=mpp deny=ppp unset=mpm
cargo run --release --example repeat -- reserve,deny,unset reserve=pppp deny=pppp unset=pmpm
```

The scores are 1/3, 3/3 and 2/3 respectively. The same loss on
`unset` recurs. No extra points accrue for a second reading of the
same problem.

## Check the budget and decide

Map A to reserve, B to deny and C to unset. Assume 100 tokens are
available for shared and project instructions after the rest of the
prompt. The following readings have only uncached input tokens.

```console
cargo run --release --example room -- 100 A=100+0+0/180+0+0/138+0+0 B=140+0+0/220+0+0/178+0+0 C=160+0+0/240+0+0/198+0+0
```

The apparent space for a project rises from 20 to 62 tokens. The
owner still keeps the 80-token original. A 42-token saving cannot
waive a required decision. Keep the failed cut, exact cases and
counterexample. Give the next editor fresh transfer tasks. An
actual release also needs measured activation and the complete
project instructions running in the real client.
