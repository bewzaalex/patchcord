# Area 6: speed

Role: judge. Runs alone, after the other areas.

Run `cargo test --release --test quality_performance -- --ignored --nocapture --test-threads 1`,
three times, and the start and memory tests the specification names. Compare each figure with
its budget in `spec/quality/performance.md`.

A finding is a budget not held in all three runs, or a figure near its budget (within a tenth)
in all three. Where one is found, find by measuring what costs the time (P-7), not by reading
the code alone.

Proof: the machine, the test, the three figures, the budget.
