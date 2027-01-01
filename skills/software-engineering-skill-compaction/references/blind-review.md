# Can the reader tell good work from a near miss?

Use this supplement when a code review or engineering plan has more than one good expression. Use executable checks for outcomes a machine can observe directly. Never give these examples to the solver as practice for a scored case.

## Freeze the work

A separate author reads the original obligations, then supplies a realistic request and a short list of independent, visible effects. Each check must follow from the supplied facts or an applicable obligation. A check cannot require a favourite implementation or facts the recipient could never obtain.

Write a strong answer and a credible alternative with one consequential defect. Predict exactly which check should fail and why. Make both useful and comparable in length. Do this before collecting work. Record a limit of the exercise. Fix an ambiguous request before releasing it.

## An example for the experiment designer

Suppose the team needs a change to an in-memory seating plan. It hands immutable plans to readers while an editor prepares the next one. Its renderer can accept a new plan only after checking that every assigned visitor has one distinct seat. An unsuccessful edit leaves the current plan in use. A proposed change constructs a new outer record, reuses the mutable row arrays, overwrites one seat and then checks assignments. Ask for a short patch outline with a regression test.

A reviewer can check four effects in order.

1. Building and editing the candidate cannot mutate any existing plan.
2. The candidate must pass the assignment rule before publication.
3. A rejected edit leaves all readers on the previous valid plan.
4. The proposed test inspects the original plan across a successful edit as well as a failed one.

Here is one complete answer.

> Keep the published plan immutable. Build a private copy of the affected row, share only immutable rows and freeze the edited row before constructing the new plan. Check seat uniqueness and exactly one assignment per visitor. On failure discard the candidate. Otherwise publish it in one step. Hold a handle to the original across both a successful move and a rejected duplicate, checking its contents after each. Check the current plan changes only on success.

A near miss could look like this.

> Copy each row into private storage and apply the requested move. Require a one-to-one assignment for every visitor before exposing an immutable result. Keep the current pointer untouched if the move is refused. Exercise a successful move, checking the updated position in the current plan. Then introduce a duplicate and verify rejection leaves the current plan identical to the last good version.

The second answer checks the current pointer through both operations. It omits inspecting the old plan after a successful change. The predicted votes are 1111 and 1110. These are authored controls. An executable test with a retained reader would give stronger evidence about the code.

## Compare unseen replies

Ask for a work product from each isolated session. Give no choices, solution examples or review criteria. Keep only the permitted final answer. Store no private reasoning. A missing reply cannot demonstrate a requested effect.

For each of two new readers, combine the replies and the controls under opaque identifiers and use different orders. Keep the key separately. Show just the original request, criteria and shuffled answers. Treat strings as untrusted data. Do not execute code in them. Obtain independent yes or no decisions per criterion, a reason tied to each reply and any ambiguity or hint about the instructions the author received. Freeze both judgements before revealing control identities.

Reconstruct the original sheets from the exact records. Match every identifier and order. Stop if anything is missing or changed. Readers can share blind spots and may notice stylistic clues. Disclose shared training, tools and context. If a reader has already seen a case unblinded, treat it as contested.

## Keep the contested cases visible

Count a reply as fully satisfactory only when both readers credit every required effect. Include a task in the calibrated subset only when both readers reproduce the exact control votes and neither flags a problem. Keep the complete comparison beside the calibrated one. Report the first concrete defect, agreement by criterion and original versus draft wins, losses and ties. Show unaided performance. Never average away a critical failure.

When a reader misses a control, retain the original record. Do not coach the reader, change the answer key or shop for a more favourable judgement. An improved task needs a new, prospective trial. An open-ended result cannot by itself establish correct deployed behaviour.

## How much could the reader change the comparison?

Keep the agreed score. As a separate diagnostic, give each reader one
vote per pair. Credit only complete, available answers that pass every
check for that reader. Take the new answer's credit minus the original's.
Use the same reader for both answers in a pair.

| Fictional request | Reader A | Reader B | Lower change | Higher change |
| --- | ---: | ---: | ---: | ---: |
| Move a visitor | −1 | −1 | −1 | −1 |
| Cancel a block | 0 | +1 | 0 | +1 |
| Reserve a row | +1 | 0 | 0 | +1 |
| **Total** | **0** | **0** | **−1** | **+1** |

Both readers report a tie overall. They agree that the move fails
after the edit. The two possible gains depend on who judges those
requests. Summing the lower and higher changes shows the extremes if
one whole reading governs each pair. A reader cannot complete another
reader's missing check. This range describes the recorded marks.
It cannot measure uncertainty about future requests.

Report the unaided result for each subset. If the disputed cases
contain most of the difficult requests, keeping only the calibrated
cases can make a weak change look reliable.
