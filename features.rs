//! Shared feature preparation for decoded thumbnail planes.
use crate::hash::{Hasher, SIDE};
use crate::refine::{pool, Clip};
use std::io::{self, BufReader, Read};

pub const MAX_COMPARISONS: usize = 100_000_000;

pub(crate) fn read_planes(
    input: impl Read,
    limit: usize,
    refine: bool,
    color: bool,
    mean64: bool,
    texture: bool,
    context: bool,
) -> Result<(Clip, Vec<crate::sadd::Color>), String> {
    let mut colors = Vec::new();
    let hasher = Hasher::new();
    let mean = mean64.then(crate::mean64::Mean64::new);
    let mut raw = Vec::new();
    let mut hashes = Vec::new();
    let mut grids = Vec::new();
    let mut traces = Vec::new();
    let mut history = [[0u8; SIDE * SIDE]; 2];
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
        if context {
            let n = hashes.len() - 1;
            if n >= 2 {
                traces.push(crate::sparse::Trace::new(
                    &history[n % 2],
                    &history[1 - n % 2],
                    &frame,
                ));
            }
            history[n % 2] = frame;
        }
        if texture {
            let hash = hashes
                .last()
                .copied()
                .flatten()
                .unwrap_or_else(|| mean.as_ref().expect("texture requires mean64").raw(&frame));
            raw.push(hash);
        }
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
    Ok((
        Clip {
            hashes,
            grids,
            raw,
            traces,
        },
        colors,
    ))
}
