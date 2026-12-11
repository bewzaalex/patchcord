# Area 9: documents and the build

Role: sweeper, what it finds weighed by a judge.

Look for:
- README.md and `assets/man/patchcord.1` saying otherwise than the specification: the keys (as
  `spec/behavior/keys.md`), the views, the settings (as `spec/behavior/config.md`);
- anything in the repository not in English (CLAUDE.md);
- CI (`.github/workflows/`) not running what the rules ask: the formatter's check (PROC-4),
  clippy, the tests;
- the packages (`packaging/`, `spec/integration/packaging.md`): what the specification asks
  and they don't do;
- a crate built in whose licence isn't in `packaging/licenses/about.toml`'s accepted list, or a
  dependency no code uses;
- the least Rust version (`rust-version` in Cargo.toml) not what CI builds with.

Proof: the file and line, and what it should say.
