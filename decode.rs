use crate::hash::{Hasher, SIDE};
use crate::refine::{pool, Clip};
use std::env;
use std::ffi::OsString;
use std::io::{self, BufReader, Read};
use std::process::{Command, Stdio};

// The work budget protects long inputs before the Cartesian product is scanned.
pub const MAX_COMPARISONS: usize = 100_000_000;
pub const MAX_FRAMES: usize = 100_000;

pub fn ffmpeg_path() -> OsString {
    env::var_os("FRAMEALIGN_FFMPEG").unwrap_or_else(|| "ffmpeg".into())
}

#[cfg(test)]
fn read_frames(input: impl Read, limit: usize, refine: bool) -> Result<Clip, String> {
    Ok(read_planes(input, limit, refine, false, false)?.0)
}

fn read_planes(
    input: impl Read,
    limit: usize,
    refine: bool,
    color: bool,
    mean64: bool,
) -> Result<(Clip, Vec<crate::sadd::Color>), String> {
    let mut colors = Vec::new();
    let hasher = Hasher::new();
    let mean = mean64.then(crate::mean64::Mean64::new);
    let mut hashes = Vec::new();
    let mut grids = Vec::new();
    let mut input = BufReader::new(input);
    let mut frame = [0u8; SIDE * SIDE];
    loop {
        match input.read(&mut frame[..1]) {
            Ok(0) => break,
            Ok(_) => (),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(format!("cannot read FFmpeg output: {e}")),
        }
        if hashes.len() == limit {
            return Err(format!("more than {limit} pictures would exceed the short-clip limit. Trim the inputs first"));
        }
        input
            .read_exact(&mut frame[1..])
            .map_err(|e| format!("truncated thumbnail: {e}"))?;
        hashes.push(match &mean {
            Some(h) => h.hash(&frame),
            None => hasher.hash(&frame),
        });
        if color {
            let mut sample = [[0u8; 64]; 3];
            sample[0] = crate::sadd::reduce(&frame);
            for plane in &mut sample[1..] {
                let mut buf = [0u8; SIDE * SIDE];
                input
                    .read_exact(&mut buf)
                    .map_err(|e| format!("truncated chroma: {e}"))?;
                *plane = crate::sadd::reduce(&buf);
            }
            colors.push(sample);
        }
        if refine {
            grids.push(pool(&frame));
        }
    }
    if hashes.is_empty() {
        return Err("no video frames were decoded".into());
    }
    Ok((Clip { hashes, grids }, colors))
}

type ResultClip = (Clip, crate::timing::Timing, Vec<crate::sadd::Color>);
use crate::source::Kind;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

// Capture both feeds at once. A failed decoder cancels the other capture.
pub fn both(opts: &crate::Options) -> Result<(ResultClip, ResultClip), String> {
    for (i, label) in ["reference", "candidate"].iter().enumerate() {
        if opts.kinds[i] == Kind::File && opts.raw[i].is_none() {
            crate::hls::check(&opts.files[i], opts.timeout.is_some())
                .map_err(|e| format!("{label}: {e}"))?;
        }
    }
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let run = |index| {
            let result = decode(opts, index, &stop);
            if result.is_err() {
                stop.store(true, Ordering::Release);
            }
            result
        };
        let left = scope.spawn(move || run(0));
        let right = run(1);
        let left = left.join().map_err(|_| "reference reader stopped")?;
        match (left, right) {
            (Ok(a), Ok(b)) => Ok((a, b)),
            (Err(e), _) if e != "cancelled" => Err(format!("reference: {e}")),
            (_, Err(e)) => Err(format!("candidate: {e}")),
            (Err(e), _) => Err(e),
        }
    })
}

fn decode(opts: &crate::Options, index: usize, stop: &AtomicBool) -> Result<ResultClip, String> {
    let kind = opts.kinds[index];
    let path = &opts.files[index];
    let address = kind.address(path)?;
    let refine = opts.refine;
    let stream = kind != Kind::File;
    let label = if stream {
        kind.label().to_string()
    } else {
        path.display().to_string()
    };
    let mut cmd = Command::new(ffmpeg_path());
    let mut chain = Vec::new();
    if let Some(seconds) = opts.duration {
        chain.push(format!("trim=duration={seconds:.6}"));
    }
    if let Some(n) = opts.frames {
        chain.push(format!("trim=end_frame={n}"));
    }
    // Declare the input range before scaling both matching thumbnails.
    if let Some(range) = opts.ranges[index] {
        chain.push(format!("setparams=range={range}"));
    }
    let color = opts.sadd;
    let mean64 = opts.mean64;
    let layout = if color {
        "split=2[grayin][colorin];[grayin]scale=32:32:flags=area,format=gray[yl];[colorin]scale=32:32:flags=area,format=yuv444p,extractplanes=u+v[cb][cr];[yl][cb][cr]vstack=inputs=3"
    } else {
        "scale=32:32:flags=area,format=gray"
    };
    chain.push(format!("settb=expr=1/1000000,showinfo=checksum=0,{layout}"));
    cmd.env_remove("FFREPORT").args([
        "-nostdin",
        "-hide_banner",
        "-loglevel",
        "info",
        "-nostats",
        "-xerror",
        "-protocol_whitelist",
        kind.protocols(),
    ]);
    if !matches!(kind, Kind::File | Kind::Stdin) {
        let micros = (opts.timeout.unwrap_or(40).min(15) * 1_000_000).to_string();
        if matches!(kind, Kind::Rtsp | Kind::RtspTls) {
            cmd.args(["-rtsp_transport", "tcp", "-timeout", &micros]);
        } else {
            cmd.args(["-rw_timeout", &micros]);
        }
        if matches!(kind, Kind::SecureWeb | Kind::RtmpTls | Kind::RtspTls) {
            cmd.args(["-tls_verify", "1"]);
        }
    }
    if let Some(spec) = opts.raw[index].as_ref() {
        spec.apply(&mut cmd, &address)?;
    }
    cmd.arg("-i").arg(address).args([
        "-map",
        &opts.selections[index].map(),
        "-an",
        "-sn",
        "-dn",
        "-vf",
        &chain.join(","),
        "-fps_mode",
        "passthrough",
        "-threads:v",
        "1",
    ]);
    if let Some(n) = opts.frames {
        cmd.args(["-frames:v", &n.to_string()]);
    }
    cmd.args(["-f", "rawvideo", "pipe:1"])
        .stdin(if kind == Kind::Stdin {
            Stdio::inherit()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("cannot start FFmpeg: {e}. Set FRAMEALIGN_FFMPEG to its path"))?;
    let log = child.stderr.take().expect("piped stderr");
    let frames = child.stdout.take().expect("piped stdout");
    let reader = std::thread::spawn(move || crate::timing::collect(log, MAX_FRAMES));
    let worker = std::thread::spawn(move || read_planes(frames, MAX_FRAMES, refine, color, mean64));
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Ok(s),
            Ok(None) => (),
            Err(_) => break Err("could not monitor FFmpeg"),
        }
        if stop.load(Ordering::Acquire) {
            break Err("cancelled");
        }
        if opts
            .timeout
            .is_some_and(|t| start.elapsed() >= Duration::from_secs(t))
        {
            break Err("capture deadline exceeded");
        }
        std::thread::sleep(Duration::from_millis(8));
    };
    if status.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    let hashes = worker.join().map_err(|_| "thumbnail reader failed")?;
    let timing = reader
        .join()
        .map_err(|_| "FFmpeg log reader failed")?
        .map_err(|e| e.to_string())?;
    let status = status?;
    if timing.hls_loss {
        return Err("FFmpeg reported missing HLS media. Capture is incomplete".into());
    }
    let hashes = hashes.map_err(|e| format!("{label}: {e}"))?;
    if !status.success() {
        // A log from a URL can contain access tokens, redirected URLs or credentials.
        let note = if stream {
            ""
        } else {
            timing.last_error.as_str()
        };
        return Err(format!("failed decoding {label} ({status}) {note}"));
    }
    Ok((hashes.0, timing, hashes.1))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_limit_keeps_flat_positions() {
        assert_eq!(
            read_frames(&[30; SIDE * SIDE * 2][..], 2, false)
                .unwrap()
                .hashes,
            vec![None, None]
        );
    }
    #[test]
    fn refuse_over_limit_and_short_reads() {
        let input = [15u8; SIDE * SIDE + 1];
        assert!(read_frames(&input[..], 2, true)
            .unwrap_err()
            .contains("truncated"));
        assert!(read_frames(&input[..], 1, true)
            .unwrap_err()
            .contains("limit"));
        assert!(read_frames(io::empty(), 1, true).is_err());
    }
}
