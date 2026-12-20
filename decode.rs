use crate::hash::{Hasher, SIDE};
use crate::refine::{pool, Clip};
use std::env;
use std::ffi::OsString;
use std::io::{self, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};

// The work budget protects long inputs before the Cartesian product is scanned.
pub const MAX_COMPARISONS: usize = 100_000_000;
pub const MAX_FRAMES: usize = 100_000;

pub fn ffmpeg_path() -> OsString {
    env::var_os("FRAMEALIGN_FFMPEG").unwrap_or_else(|| "ffmpeg".into())
}

fn read_frames(input: impl Read, limit: usize, refine: bool) -> Result<Clip, String> {
    let hasher = Hasher::new();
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
        hashes.push(hasher.hash(&frame));
        if refine {
            grids.push(pool(&frame));
        }
    }
    if hashes.is_empty() {
        return Err("no video frames were decoded".into());
    }
    Ok(Clip { hashes, grids })
}

pub fn decode(
    path: &Path,
    limit: usize,
    refine: bool,
    raw: Option<&crate::input::RawSpec>,
) -> Result<(Clip, crate::timing::Timing), String> {
    if !path.is_file() {
        return Err(format!(
            "expected a regular local file, got {}",
            path.display()
        ));
    }
    let local = path
        .canonicalize()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut cmd = Command::new(ffmpeg_path());
    // Display order, one thumbnail per decoded picture. Do not convert cadence.
    let filter = format!(
        "settb=expr=1/1000000,showinfo=checksum=0,scale={SIDE}:{SIDE}:flags=area,format=gray"
    );
    cmd.env_remove("FFREPORT").args([
        "-nostdin",
        "-hide_banner",
        "-loglevel",
        "info",
        "-nostats",
        "-xerror",
        "-protocol_whitelist",
        "file",
    ]);
    if let Some(spec) = raw {
        spec.apply(&mut cmd, &local)?;
    }
    cmd.arg("-i")
        .arg(local)
        .args([
            "-map",
            "0:V:0",
            "-an",
            "-sn",
            "-dn",
            "-vf",
            &filter,
            "-fps_mode",
            "passthrough",
            "-threads:v",
            "1",
            "-f",
            "rawvideo",
            "pipe:1",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("cannot start FFmpeg: {e}. Set FRAMEALIGN_FFMPEG to its path"))?;
    let log = child.stderr.take().expect("piped stderr");
    let reader = std::thread::spawn(move || crate::timing::collect(log, limit));
    let stream = child.stdout.take().expect("FFmpeg stdout is piped");
    let hashes = read_frames(stream, limit, refine);
    if hashes.is_err() {
        let _ = child.kill();
    }
    let status = child
        .wait()
        .map_err(|e| format!("cannot wait for FFmpeg: {e}"))?;
    let timing = reader
        .join()
        .map_err(|_| "FFmpeg log reader failed")?
        .map_err(|e| e.to_string())?;
    let hashes = hashes.map_err(|e| format!("{}: {e}", path.display()))?;
    if !status.success() {
        return Err(format!(
            "failed decoding {} ({status}) {}",
            path.display(),
            timing.last_error
        ));
    }
    Ok((hashes, timing))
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
