# Area 7: PipeWire

Role: judge. Read `spec/integration/pipewire.md`, `spec/model/`, `src/pipewire/` and
`src/model/`.

Find the versions installed (`pipewire --version`, `wireplumber --version`) and fetch the source
of those versions from their upstream repositories into a scratch directory. For what Patchcord
reads, writes and shows, check against that source:
- that what Patchcord reads means what it takes it to mean, in every plugin that makes it (ALSA,
  Bluetooth, others), not in one alone;
- that what Patchcord writes is taken as it means it, and what is refused is told as the
  specification says;
- that what PipeWire changes without telling is read again (INTEGRATION-PIPEWIRE-READ-01), and
  what it tells is not read again needlessly.

Check each against the graph base: how many graphs, and which, bear it out or don't; and run
the test that reads all of it: `cargo test --release --test model_graph -- --ignored
model_graph_on_the_graph_base`.

Run the live tests that only read: `cargo test --release --test pipewire_live
integration_pipewire_read_01 -- --ignored`. Run nothing that changes the live graph.

Proof: the source file and line at the version, the graphs of the base by file, the test's
output.
