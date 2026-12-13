# Area 3: the tests against the specification

Role: judge. Work in this agent's own git worktree: it breaks code to check tests, and puts it
back.

Look for:
- a requirement whose acceptance names a test that doesn't exist, or a test that checks
  something else than the requirement says;
- a test that can't fail: for each requirement's test, break the code that meets the
  requirement in the way the requirement forbids, run the test, and see it fail; one that
  still passes is a finding. Try the code's plainest wrong turns (a condition reversed, a
  branch taken away, a value changed);
- a test that passes or fails by chance: run the suite twice, look for what depends on time,
  order or the machine;
- a test named otherwise than its requirement's ID (spec/README.md).

Run `cargo test` before and after; leave the worktree as it was, and remove its target when
done.

Proof: the test's name, the change made to the code, and the test passing with it.
