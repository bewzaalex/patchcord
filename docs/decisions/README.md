# Decisions

How Patchcord is made, where there was a choice: what was chosen, from what, and why. The
specification says what Patchcord does; a decision says how it does it. So a decision can
change without a change to the specification, and the specification never names one.

## A decision

One file a decision, `NNNN-<name>.md`, numbered in the order the decisions are made; a number
is never reused.

    # NNNN — <what was chosen, in a few words>

    Status: proposed | accepted | replaced by NNNN

    ## Question
    What had to be chosen, and what the answer must meet: the requirement IDs, and
    criteria of its own where the requirements don't say.

    ## Options
    Each option considered, with what was measured or found about it.

    ## Decision
    What was chosen, and why.

    ## Consequences
    What follows from it, good and bad.

A decision is proposed by AI or the maintainer and accepted by the maintainer (PROC-1), in a
commit of its own (PROC-2). An accepted decision is not rewritten: a new decision replaces
it, and the old one's status names the new one, so why it was left stays readable.
