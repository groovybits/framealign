# Maintaining FrameAlign in Perception Studio

The [VideoBench release checklist](https://github.com/groovybits/videobench/blob/main/RELEASE-CHECKLIST.md) coordinates Perception Studio. Use the [roadmap](https://ensomnia.net/lab/roadmap/) to find the next milestone. For example, the 1.1.1 web player uses the 1.1.0 suite manifest. Leave the suite tags in place for a web-only patch.

Start with `git status --short --branch` and `git rev-parse HEAD`. Preserve existing work. Follow [CONTRIBUTING.md](CONTRIBUTING.md) on a focused branch from current `main`. Link related pull requests and merge to `main` after review and checks. For a backport, confirm the maintenance branch (for example `release/1.1`) and open a separate pull request linking the original commit.

## Check the matching core

Run from the repository root with the [CLI test tools](CONTRIBUTING.md#run-a-local-check) and [C library prerequisites](c-api/README.md#build-and-install).

```sh
cargo fmt --check
cargo test --locked --offline
cargo build --locked --offline
python3 -B -m unittest test_vmaf_cli
python3 edits.py target/debug/framealign
make -C c-api check
```

Check the generated edits against their known gaps. The C and Rust examples must agree on 11 pairs after dropping picture 5, with `6 5 0` at row 5. Record the [ABI version](c-api/README.md#compatibility-and-safety) separately from the package version. Rolling comparisons for long recordings remain exploratory.

## Coordinate a stable release

1. For a new core pin, choose an unused `framealign` version. Update `Cargo.toml`, `Cargo.lock`, [README](README.md), [crate guide](CRATE.md), [changelog](CHANGELOG.md) and [release entry](.github/RELEASES.md). Keep the same pin and verified archive when reusing a component.
2. Give VideoBench the tested commit and version for both `components.core` and `browser_matcher` in `suite.json`. Rebuild the browser matcher and linked FFmpeg against that core. Run [the two-crate consumer check](https://github.com/groovybits/ffmpeg-phalign/blob/main/RELEASING.md#check-the-filters) from clean pinned sources.
3. Follow the suite checklist for authorized publication. Verify the [crates.io archive](https://crates.io/crates/framealign), checksum and source commit. Verify this repository’s tag before VideoBench publishes. For 1.1.0, compare `git rev-parse "suite-v1.1.0^{commit}"` with `components.core.revision` in the suite manifest.

After VideoBench publishes the stable release, set [published-suite](.github/published-suite) to the exact tag in a separate change to `main`. The [notes workflow](.github/workflows/release-notes.yml) checks the existing tag and manifest pin. Verify the public [GitHub release](https://github.com/groovybits/framealign/releases) against [the entry for that tag](.github/RELEASES.md).

## Resume or recover

Leave the next maintainer or agent the branch, commit, pull request, suite tag, checks and results, publication links, blocker and next action. Recheck each channel and retry only the failed step. Preserve published tags and successful crate uploads. Use a new version for changed source. Restore the previous tested CLI and FFmpeg together if the new pair fails.
