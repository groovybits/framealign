mod align;
mod decode;
mod hash;
mod input;
mod refine;
mod report;
mod timing;
mod window;

use std::env;
use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "FrameAlign - match decoded pictures in two local videos

Usage: framealign [OPTIONS] REFERENCE CANDIDATE

  -o, --output FILE   Write a new JSON report. Default is stdout.
  --max-distance N    Maximum different hash bits, 0-63 (default 8)
  --margin N          Minimum hash lead over runner-up, 1-63 (default 4)
  --window N          Radius during normal tracking (default 4)
  --search N          Radius for initial lock or recovery (default 96)
  --global            Compare all frame combinations with thumbnail refinement
  --hash-only         Global hash matching without thumbnails
  --left-raw SPEC     Uncompressed reference, e.g. 640x360:yuv420p:24
  --right-raw SPEC    Uncompressed candidate, e.g. 1920x1080:yuv420p10le:30000/1001
  --                  Treat remaining arguments as file names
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
    radius: usize,
    search: usize,
    raw: [Option<input::RawSpec>; 2],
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
    let mut args = args.into_iter();
    let mut files = Vec::new();
    let mut output = None;
    let mut refine = true;
    let mut global = false;
    let mut radius = None;
    let mut search = None;
    let mut raw = [None, None];
    let (mut distance, mut margin) = (8, 4);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help" | "-h") => return Ok(Action::Help),
            Some("--version" | "-V") => return Ok(Action::Version),
            Some("--hash-only") => refine = false,
            Some("--global") => global = true,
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
    let files = files
        .try_into()
        .map_err(|_| "expected two local video files. Use --help for usage")?;
    if global && !refine {
        return Err("choose --global or --hash-only".into());
    }
    global |= !refine;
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
        radius,
        search,
        raw,
    })))
}

fn compute(opts: Options) -> Result<u8, String> {
    if let Some(path) = &opts.output {
        if path.symlink_metadata().is_ok() {
            return Err(format!("output already exists: {}", path.display()));
        }
    }
    let (first, lclock) = decode::decode(
        &opts.files[0],
        decode::MAX_FRAMES,
        opts.refine,
        opts.raw[0].as_ref(),
    )?;
    let limit = if opts.global {
        decode::MAX_FRAMES.min(decode::MAX_COMPARISONS / first.hashes.len())
    } else {
        decode::MAX_FRAMES
    };
    let (second, rclock) =
        decode::decode(&opts.files[1], limit, opts.refine, opts.raw[1].as_ref())?;
    let a = if opts.global {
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
    let data = report::json(&a, &opts, &lclock, &rclock);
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
    fn refuse_invalid_arguments() {
        for args in [
            "",
            "foo",
            "a b c",
            "--unknown a b",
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
