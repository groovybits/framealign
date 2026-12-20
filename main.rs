mod align;
mod decode;
mod hash;
mod hls;
mod holds;
mod input;
pub mod mean64;
mod mixture;
mod overlay;
mod phase;
mod refine;
mod report;
mod sadd;
mod source;
mod temporal;
mod timing;
mod window;

use std::env;
use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str =
    "FrameAlign - match pictures in two local files, streams or bounded live captures

Usage: framealign [OPTIONS] REFERENCE CANDIDATE

  -o, --output FILE   Write a new JSON report. Default is stdout.
  --phash METHOD      DCT pHash threshold: median63 (default) or mean64
  --max-distance N    Maximum different hash bits, 0-63 (default 8)
  --margin N          Minimum hash lead over runner-up, 1-63 (default 4)
  --window N          Radius during normal tracking (default 4)
  --search N          Radius for initial lock or recovery (default 96)
  --sadd              Measure luma and chroma changes and test color ties
  --temporal          Try motion windows for ambiguous frames (experimental)
  --check-mixes       Withhold suspected temporal mixtures (experimental)
  --check-phase       Add a motion phase test to --check-mixes (implies it)
  --recover-overlays  Match unchanged regions around fixed overlays (experimental)
  --global            Compare all frame combinations with thumbnail refinement
  --hash-only         Global hash matching without thumbnails
  --left-range RANGE  Interpret reference samples as full or limited range
  --right-range RANGE Interpret candidate samples as full or limited range
  --left-raw SPEC     Uncompressed reference, e.g. 640x360:yuv420p:24
  --right-raw SPEC    Uncompressed candidate, e.g. 1920x1080:yuv420p10le:30000/1001
  --duration SECONDS  Bound both captures by media time (default 10 on URL/stdin)
  --frames N          Stop after at most N pictures per side
  --timeout SECONDS   Wall-clock deadline per capture (default duration + 30 on streams)
  --left-video N      Select reference video by zero-based video ordinal
  --right-video N     Select candidate video by zero-based video ordinal
  --left-program ID   Select a program number in the reference transport stream
  --right-program ID  Select a program number in the candidate transport stream
  --                  Treat remaining arguments as input names

Use a single - for standard input. Trusted URLs may use HTTP(S), RTSP(S),
RTMP(S), UDP, RTP, SRT or TCP when supported by the installed FFmpeg.
Both inputs open concurrently. Alignment runs after the bounded capture.
A partial or complete result describes the sampled interval only.
  -h, --help          Show this help
  -V, --version       Show the version

Pairs are zero-based [reference, candidate, Hamming distance].
A complete map describes coverage only. Check gaps before comparing quality.
Exit codes: 0 some pairs, 1 error, 2 no pairs. Requires FFmpeg on PATH
or FRAMEALIGN_FFMPEG set to its executable. For short clips, up to
100,000 frames per file. Global modes allow 100,000,000 comparisons.";

#[derive(Debug)]
struct Options {
    files: [PathBuf; 2],
    output: Option<PathBuf>,
    distance: u32,
    margin: u32,
    refine: bool,
    global: bool,
    temporal: bool,
    sadd: bool,
    mean64: bool,
    check_mixes: bool,
    check_phase: bool,
    recover_overlays: bool,
    radius: usize,
    search: usize,
    ranges: [Option<&'static str>; 2],
    raw: [Option<input::RawSpec>; 2],
    kinds: [source::Kind; 2],
    selections: [source::Select; 2],
    duration: Option<f64>,
    frames: Option<usize>,
    timeout: Option<u64>,
}

enum Action {
    Run(Box<Options>),
    Help,
    Version,
}

fn number(arg: Option<OsString>, flag: &str, min: u32) -> Result<u32, String> {
    arg.and_then(|v| v.to_str().and_then(|s| s.parse::<u32>().ok()))
        .filter(|v| (min..=63).contains(v))
        .ok_or_else(|| format!("{flag} requires a whole number from {min} to 63"))
}

fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Action, String> {
    let mut selections = [source::Select::default(), source::Select::default()];
    let (mut duration, mut frames, mut timeout) = (None, None, None);
    let mut args = args.into_iter();
    let mut files = Vec::new();
    let mut output = None;
    let mut refine = true;
    let mut global = false;
    let mut temporal = false;
    let mut sadd = false;
    let mut mean64 = false;
    let mut check_mixes = false;
    let mut check_phase = false;
    let mut recover_overlays = false;
    let mut radius = None;
    let mut search = None;
    let mut ranges = [None, None];
    let mut raw = [None, None];
    let (mut distance, mut margin) = (8, 4);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("-") => files.push(PathBuf::from("-")),
            Some("--duration") => {
                duration = Some(
                    args.next()
                        .and_then(|s| s.to_str()?.parse::<f64>().ok())
                        .filter(|d| (0.001..=86400.0).contains(d))
                        .ok_or("--duration needs 0.001 to 86400 seconds")?,
                );
            }
            Some("--frames") => {
                frames = Some(
                    args.next()
                        .and_then(|s| s.to_str()?.parse::<usize>().ok())
                        .filter(|n| (1..=decode::MAX_FRAMES).contains(n))
                        .ok_or("--frames needs 1 to 100000 pictures")?,
                );
            }
            Some("--timeout") => {
                timeout = Some(
                    args.next()
                        .and_then(|s| s.to_str()?.parse::<u64>().ok())
                        .filter(|n| (1..=172800).contains(n))
                        .ok_or("--timeout needs 1 to 172800 seconds")?,
                );
            }
            Some(
                flag @ ("--left-video" | "--right-video" | "--left-program" | "--right-program"),
            ) => {
                let idx = usize::from(flag.starts_with("--right"));
                let value = args
                    .next()
                    .and_then(|s| s.to_str()?.parse::<u16>().ok())
                    .ok_or_else(|| format!("{flag} needs a nonnegative integer up to 65535"))?;
                if flag.ends_with("program") {
                    selections[idx].program = Some(value)
                } else {
                    selections[idx].video = usize::from(value)
                }
            }
            Some("--help" | "-h") => return Ok(Action::Help),
            Some("--version" | "-V") => return Ok(Action::Version),
            Some("--hash-only") => refine = false,
            Some("--global") => global = true,
            Some("--check-mixes") => check_mixes = true,
            Some("--check-phase") => {
                check_mixes = true;
                check_phase = true;
            }
            Some("--recover-overlays") => recover_overlays = true,
            Some("--sadd") => sadd = true,
            Some("--phash") => {
                mean64 = match args.next().as_deref().and_then(|s| s.to_str()) {
                    Some("mean64") => true,
                    Some("median63") => false,
                    _ => return Err("--phash requires median63 or mean64".into()),
                }
            }
            Some("--temporal") => temporal = true,
            Some(flag @ ("--window" | "--search")) => {
                let value = args
                    .next()
                    .and_then(|n| n.to_str().and_then(|s| s.parse::<usize>().ok()))
                    .filter(|v| (1..=4096).contains(v))
                    .ok_or_else(|| format!("{flag} requires 1 to 4096 frames"))?;
                if flag == "--window" {
                    radius = Some(value)
                } else {
                    search = Some(value)
                }
            }
            Some(flag @ ("--left-range" | "--right-range")) => {
                let side = usize::from(flag == "--right-range");
                if ranges[side].is_some() {
                    return Err(format!("duplicate {flag}"));
                }
                ranges[side] = Some(match args.next().as_deref().and_then(|v| v.to_str()) {
                    Some("limited") => "limited",
                    Some("full") => "full",
                    _ => return Err(format!("{flag} requires full or limited")),
                });
            }
            Some(flag @ ("--left-raw" | "--right-raw")) => {
                let idx = usize::from(flag == "--right-raw");
                if raw[idx].is_some() {
                    return Err(format!("duplicate {flag}"));
                }
                raw[idx] = Some(
                    args.next()
                        .and_then(|s| s.into_string().ok())
                        .ok_or("missing raw format")?
                        .parse()?,
                );
            }
            Some("--") => {
                files.extend(args.map(PathBuf::from));
                break;
            }
            Some("--output" | "-o") => {
                if output.is_some() {
                    return Err("supply only one report path".into());
                }
                let dest = args.next().ok_or("--output requires a file name")?;
                output = Some(PathBuf::from(dest));
            }
            Some("--max-distance") => distance = number(args.next(), "--max-distance", 0)?,
            Some("--margin") => margin = number(args.next(), "--margin", 1)?,
            Some(s) if s.starts_with('-') => {
                return Err(format!("unknown option {s}. Use --help for usage"))
            }
            _ => files.push(PathBuf::from(arg)),
        }
    }
    let files: [PathBuf; 2] = files
        .try_into()
        .map_err(|_| "expected two video inputs. Use --help for usage")?;
    let kinds = [
        source::Kind::detect(&files[0])?,
        source::Kind::detect(&files[1])?,
    ];
    if kinds == [source::Kind::Stdin; 2] {
        return Err("only one input can read stdin".into());
    }
    for i in 0..2 {
        if kinds[i] != source::Kind::File && raw[i].is_some() {
            return Err("raw layout requires a regular file. Pipe self-describing media such as MPEG-TS or Y4M".into());
        }
    }
    if kinds.iter().any(|k| *k != source::Kind::File) {
        if duration.is_none() && frames.is_none() {
            duration = Some(10.0);
        }
        timeout.get_or_insert_with(|| duration.map_or(120, |s| s.ceil() as u64 + 30));
    }
    if global && !refine {
        return Err("choose --global or --hash-only".into());
    }
    if !refine && check_mixes {
        return Err("--check-mixes needs thumbnails".into());
    }
    global |= !refine;
    if global && recover_overlays {
        return Err("--recover-overlays requires tracking mode".into());
    }
    if global && sadd {
        return Err("--sadd requires tracking mode".into());
    }
    if global && temporal {
        return Err("--temporal requires tracking mode".into());
    }
    if global && (radius.is_some() || search.is_some()) {
        return Err("window sizes require tracking mode".into());
    }
    let radius = radius.unwrap_or(4);
    let search = search.unwrap_or(96.max(radius));
    if search < radius {
        return Err("--search must cover --window".into());
    }
    Ok(Action::Run(Box::new(Options {
        files,
        output,
        distance,
        margin,
        refine,
        global,
        temporal,
        sadd,
        mean64,
        check_mixes,
        check_phase,
        recover_overlays,
        radius,
        search,
        raw,
        ranges,
        kinds,
        selections,
        duration,
        frames,
        timeout,
    })))
}

fn compute(opts: Options) -> Result<u8, String> {
    if let Some(path) = &opts.output {
        if path.symlink_metadata().is_ok() {
            return Err(format!("output already exists: {}", path.display()));
        }
    }
    let ((first, lclock, lc), (second, rclock, rc)) = decode::both(&opts)?;
    if opts.global
        && first.hashes.len().saturating_mul(second.hashes.len()) > decode::MAX_COMPARISONS
    {
        return Err("global comparison budget exceeded. Use tracking or cap --frames".into());
    }
    let mut a = if opts.global {
        let mut map = align::align(&first.hashes, &second.hashes, opts.distance, opts.margin);
        if opts.refine {
            refine::resolve(&first, &second, &mut map, opts.distance);
        }
        map
    } else {
        window::track(
            &first,
            &second,
            opts.radius,
            opts.search,
            opts.distance,
            opts.margin,
        )
    };
    let mut recovered = if opts.temporal {
        temporal::resolve(&first, &second, &mut a, opts.search, opts.distance)?
    } else {
        Vec::new()
    };
    let mut picked = if opts.sadd {
        sadd::recover(
            &lc,
            &rc,
            &mut a,
            opts.search,
            &first.hashes,
            &second.hashes,
            opts.distance,
        )?
    } else {
        Vec::new()
    };
    if opts.temporal && opts.sadd {
        recovered.extend(temporal::anchored(
            &first,
            &second,
            [&lc, &rc],
            &mut a,
            opts.search,
            opts.distance,
        ));
        recovered.sort_unstable();
    }
    if opts.sadd {
        sadd::opposed_singleton(&lc, &rc, &mut a);
        if a.pairs.is_empty() {
            picked.clear();
            recovered.clear();
        }
    }
    let overlay = opts
        .recover_overlays
        .then(|| overlay::recover(&first, &second, &mut a, opts.search, opts.distance));
    let review = opts.check_mixes.then(|| {
        let r = mixture::filter(&first.grids, &second.grids, &mut a, opts.check_phase);
        recovered.retain(|&i| a.left[i] == align::Reason::Matched);
        picked.retain(|&i| a.left[i] == align::Reason::Matched);
        r
    });
    let mut data = report::json(&a, &opts, &lclock, &rclock, &recovered);
    if opts.sadd {
        sadd::append(&mut data, &lc, &rc, &a, &picked);
        holds::append(
            &mut data,
            [&lc, &rc],
            [&lclock, &rclock],
            [&first.hashes, &second.hashes],
            &a,
            &opts,
        );
    }

    if let Some(v) = overlay {
        v.append(&mut data, &a);
    }
    if let Some(r) = review {
        r.append(&mut data);
    }
    if let Some(path) = opts.output {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| format!("cannot create {}: {e}", path.display()))?;
        file.write_all(data.as_bytes())
            .and_then(|_| file.sync_all())
            .map_err(|e| format!("incomplete report {}: {e}", path.display()))?;
        eprintln!(
            "{} | {} pairs | {} reference gaps | {} candidate gaps | {}",
            report::status(&a),
            a.pairs.len(),
            first.hashes.len() - a.pairs.len(),
            second.hashes.len() - a.pairs.len(),
            path.display()
        );
    } else {
        let mut out = io::stdout().lock();
        out.write_all(data.as_bytes())
            .and_then(|_| out.flush())
            .map_err(|e| e.to_string())?;
    }
    Ok(if a.pairs.is_empty() { 2 } else { 0 })
}

fn run() -> Result<u8, String> {
    match parse(env::args_os().skip(1))? {
        Action::Run(opts) => compute(*opts),
        Action::Help => {
            println!("{HELP}");
            Ok(0)
        }
        Action::Version => {
            println!("framealign {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("framealign: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn opts(args: &str) -> Result<Action, String> {
        parse(args.split_whitespace().map(OsString::from))
    }
    #[test]
    fn validates_flags_and_separator() {
        let Action::Run(o) = opts("--margin 3 --max-distance 0 -o x -- -test.mp4 b").unwrap()
        else {
            panic!()
        };
        assert_eq!(o.distance, 0);
        assert_eq!(o.margin, 3);
        assert_eq!(o.files[0], PathBuf::from("-test.mp4"));
        assert_eq!(o.output, Some(PathBuf::from("x")));
    }
    #[test]
    fn phash_threshold_is_explicit() {
        for (args, mean64) in [
            ("a b", false),
            ("--phash mean64 a b", true),
            ("--phash median63 a b", false),
        ] {
            let Action::Run(o) = opts(args).unwrap() else {
                panic!()
            };
            assert_eq!(o.mean64, mean64);
        }
    }
    #[test]
    fn phase_is_opt_in_and_implies_mix_review() {
        for (args, mix, phase) in [
            ("a b", false, false),
            ("--check-mixes a b", true, false),
            ("--check-phase a b", true, true),
            ("--check-phase --check-mixes a b", true, true),
        ] {
            let Action::Run(o) = opts(args).unwrap() else {
                panic!()
            };
            assert_eq!((o.check_mixes, o.check_phase), (mix, phase));
        }
    }
    #[test]
    fn refuse_invalid_arguments() {
        for args in [
            "",
            "foo",
            "a b c",
            "--unknown a b",
            "--phash random a b",
            "--temporal --global a b",
            "--temporal --hash-only a b",
            "--check-mixes --hash-only a b",
            "--check-phase --hash-only a b",
            "--recover-overlays --global a b",
            "--margin 0 a b",
            "--margin 64 a b",
            "--max-distance 64 a b",
            "--max-distance -1 a b",
            "a b -o",
            "-o x -o y a b",
        ] {
            assert!(opts(args).is_err(), "{args}");
        }
    }
}

#[cfg(test)]
mod range_tests {
    use super::*;
    fn parsed(s: &str) -> Result<Box<Options>, String> {
        if let Action::Run(v) = parse(s.split_whitespace().map(OsString::from))? {
            Ok(v)
        } else {
            Err("expected analysis".into())
        }
    }
    #[test]
    fn range_is_per_input_and_optional() {
        assert_eq!(parsed("a b").unwrap().ranges, [None, None]);
        assert_eq!(
            parsed("--right-range full a b").unwrap().ranges,
            [None, Some("full")]
        );
        assert_eq!(
            parsed("--right-range limited --left-range full a b")
                .unwrap()
                .ranges,
            [Some("full"), Some("limited")]
        );
    }
    #[test]
    fn ranges_are_fixed_labels() {
        for arg in [
            "--left-range",
            "--right-range full,negate a b",
            "--left-range full --left-range limited a b",
        ] {
            assert!(parsed(arg).is_err());
        }
    }
}
