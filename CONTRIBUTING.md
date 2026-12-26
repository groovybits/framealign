# Contributing to FrameAlign

Maintaining a release? Follow the [branch, verification and handoff steps](RELEASING.md).

A useful first change is a small edit with a known answer. For example, trim a generated clip and check which picture should match immediately after the cut.

## Run a local check

Clone your fork, create a branch and run these commands from the repository root. Use Rust 1.75 or newer with Cargo. The first test checks that limiting the output preserves gaps and status. The last command needs Python 3.10+ and FFmpeg on `PATH` with FFV1 and libx264.

```sh
cargo test --locked --offline output_limit_preserves_input_gaps_and_status
cargo build --locked --offline
python3 edits.py target/debug/framealign
```

[edits.py](edits.py) generates temporary clips and checks the exact frame indices against its edit list. Expect a `PASS` line for each case. Try [the five-second demo](README.md#run-the-five-second-demo) to inspect a report visually.

## Find the code

- [main.rs](main.rs) handles CLI options. [decode.rs](decode.rs) runs FFmpeg and reads the pictures used for matching.
- [engine.rs](engine.rs) runs the comparison. [align.rs](align.rs) defines pairs and gap reasons. [report.rs](report.rs) writes JSON.
- [api.rs](api.rs) exposes the Rust interface. [bridge.rs](bridge.rs) connects the same core to the FFmpeg filter.

## Share a change

Tests for shifted starts, repeated frames, field order and timestamp gaps are welcome. Give the expected zero-based pairs and gaps for each input order. A gap may mean the matcher was uncertain. Tell us how you know a picture was actually removed.

For a pull request, explain the change and list the checks you ran. For a report, include the CLI and FFmpeg versions, command, expected result and observed frame indices. Share generated examples. Leave out private recordings, local paths, credentials, tokens and signed URLs.

[Report a problem](https://github.com/groovybits/framealign/issues/new/choose) · [Project wiki](https://github.com/groovybits/framealign/wiki) · [Perception Studio discussions](https://github.com/groovybits/videobench/discussions)
