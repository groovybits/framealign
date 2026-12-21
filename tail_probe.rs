//! Measure one-sided evidence after the last pair. Build separately with rustc.
//! Nothing here is linked into the scoring path or changes the shared map.
#![allow(dead_code)]
mod align;
mod cadence;
mod chroma;
mod consensus;
mod context;
mod engine;
mod excursion;
mod exposure;
mod features;
mod hash;
mod mean64;
mod mixture;
mod overlay;
mod recovery;
mod refine;
mod replay;
mod sadd;
mod scenes;
mod sequence;
mod sparse;
mod temporal;
mod texture;
mod window;

use align::{Alignment, Reason};
use refine::{Clip, Grid};
use sadd::Color;
use std::io::{self, Read, Write};

const REACH: usize = 32;
const MAX_ERROR: u64 = 256 * 4 * 4 * 2 * 2;

fn luma(x: &Grid, y: &Grid) -> u64 {
    x.iter()
        .zip(y)
        .map(|(a, b)| u64::from(a.abs_diff(*b)).pow(2))
        .sum()
}

fn chroma(x: &Color, y: &Color) -> u64 {
    x[1..]
        .iter()
        .flatten()
        .zip(y[1..].iter().flatten())
        .map(|(a, b)| u64::from(a.abs_diff(*b)).pow(2))
        .sum()
}

// The three transitions end at the proposed pair. Compare against a one-step
// slip in either direction and against an extra hold at the center. At EOF a
// nonexistent future sample casts no vote. A tie never passes.
fn wins<T>(a: &[T], b: &[T], i: usize, j: usize, error: fn(&T, &T) -> u64) -> bool {
    let beats = |x, y| 20 * x < 19 * y;
    let cost = |u, v| error(&a[u], &b[v]);
    let center = cost(i, j);
    if !beats(center, cost(i - 1, j))
        || !beats(center, cost(i, j - 1))
        || (i + 1 < a.len() && !beats(center, cost(i + 1, j)))
        || (j + 1 < b.len() && !beats(center, cost(i, j + 1)))
    {
        return false;
    }
    let run = |u, v| (0..3).map(|t| cost(u - t, v - t)).sum::<u64>();
    let aligned = run(i, j);
    beats(aligned, run(i - 1, j)) && beats(aligned, run(i, j - 1))
}

// Center the two incoming changes and the residual spatially. The first
// result measures common motion. The second bounds projected delay at 1/8
// of a picture using the mean of both velocities. All cells are sums of
// four luma samples. No absolute time or reference side enters the test.
fn transition(a0: &Grid, a1: &Grid, b0: &Grid, b1: &Grid) -> (bool, bool) {
    let (mut x, mut y, mut r, mut xx, mut yy, mut xy, mut dr) =
        (0i64, 0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
    for k in 0..256 {
        let u = i64::from(a1[k]) - i64::from(a0[k]);
        let v = i64::from(b1[k]) - i64::from(b0[k]);
        let residual = i64::from(b1[k]) - i64::from(a1[k]);
        x += u;
        y += v;
        r += residual;
        xx += u * u;
        yy += v * v;
        xy += u * v;
        dr += (u + v) * residual;
    }
    let power = 256 * (xx + yy) - x * x - y * y;
    let agreement = 256 * xy - x * y;
    let shift = (256 * dr - (x + y) * r).abs();
    (4 * agreement > power, 16 * shift <= power + 2 * agreement)
}

fn anchor(pairs: &[(usize, usize, u32)]) -> Option<(usize, usize)> {
    let [.., (u, v, _), (i, j, _)] = *pairs else {
        return None;
    };
    let step = i.checked_sub(u)?;
    (step > 0 && step <= 8 && j.checked_sub(v)? == step).then_some((i, j))
}

fn candidates(
    a: &Clip,
    b: &Clip,
    x: &[Color],
    y: &[Color],
    base: &Alignment,
) -> Vec<(usize, usize, u32)> {
    let Some((u, v)) = anchor(&base.pairs) else {
        return vec![];
    };
    let (g, h) = (&a.grids, &b.grids);
    let n = REACH.min(g.len() - u - 1).min(h.len() - v - 1);
    if n == 0 {
        return vec![];
    }
    let (da, db) = (window::repeats(a), window::repeats(b));
    // A scratch map lets the existing replay check remove a competing run
    // without changing the input map. The third value is a diagnostic stage.
    let mut scratch = Alignment {
        left: base.left.clone(),
        right: base.right.clone(),
        pairs: vec![],
        resolved_left: vec![],
    };
    for k in 1..=n {
        let (i, j) = (u + k, v + k);
        if i.min(j) < 3
            || base.left[i] != Reason::Ambiguous
            || base.right[j] != Reason::Ambiguous
            || da[i].duplicate
            || db[j].duplicate
        {
            continue;
        }
        let (Some(ha), Some(hb)) = (a.hashes[i], b.hashes[j]) else {
            continue;
        };
        if (ha ^ hb).count_ones() > 8
            || (0..4).any(|t| luma(&g[i - t], &h[j - t]) > MAX_ERROR)
            || !wins(g, h, i, j, luma)
        {
            continue;
        }
        let mut phase = true;
        let moving = (0..3).all(|t| {
            let (yes, small) = transition(&g[i - t - 1], &g[i - t], &h[j - t - 1], &h[j - t]);
            phase &= small;
            yes
        });
        if !moving {
            continue;
        }
        let level = if !wins(x, y, i, j, chroma) {
            1
        } else if !phase {
            2
        } else {
            3
        };
        scratch.pairs.push((i, j, level));
    }
    replay::screen(a, b, x, y, &mut scratch);
    scratch.pairs
}

fn read_clip(input: &mut impl Read, n: usize) -> Result<(Clip, Vec<Color>), String> {
    if !(1..=2048).contains(&n) {
        return Err("Invalid length".into());
    }
    let mut bytes = input.take(n as u64 * 3072);
    let result = features::read_planes(&mut bytes, n, true, true, true, true, true)?;
    if bytes.limit() != 0 {
        return Err("Missing thumbnails".into());
    }
    Ok(result)
}

fn main() -> Result<(), String> {
    let mut input = io::stdin().lock();
    let mut out = io::stdout().lock();
    let setup = engine::Tuning {
        distance: 8,
        margin: 4,
        radius: 4,
        search: 96,
        global: false,
        relock: true,
        texture: true,
        blend_guard: true,
        context: true,
        guard_replays: true,
        refine: true,
        temporal: true,
        sadd: true,
        check_mixes: true,
        recover_overlays: true,
    };
    loop {
        let mut head = [0u8; 4];
        if input.read(&mut head[..1]).map_err(|e| e.to_string())? == 0 {
            return Ok(());
        }
        input
            .read_exact(&mut head[1..])
            .map_err(|e| e.to_string())?;
        let (a, x) = read_clip(
            &mut input,
            usize::from(u16::from_le_bytes([head[0], head[1]])),
        )?;
        let (b, y) = read_clip(
            &mut input,
            usize::from(u16::from_le_bytes([head[2], head[3]])),
        )?;
        let base = engine::compare(&a, &b, &x, &y, &setup, None)?.map;
        let proposed = candidates(&a, &b, &x, &y, &base);
        writeln!(out, "{:?}|{:?}", base.pairs, proposed).map_err(|e| e.to_string())?;
    }
}

#[cfg(test)]
mod end_tests {
    use super::*;
    #[test]
    fn require_two_compatible_positions() {
        assert_eq!(anchor(&[(2, 1, 0)]), None);
        assert_eq!(anchor(&[(2, 1, 0), (4, 4, 1)]), None);
        assert_eq!(anchor(&[(2, 1, 0), (11, 10, 1)]), None);
        assert_eq!(anchor(&[(2, 1, 0), (10, 9, 2)]), Some((10, 9)));
    }
    #[test]
    fn edge_hold_and_slip() {
        let a = [1u32, 3, 4, 9];
        let err = |x: &u32, y: &u32| u64::from(x.abs_diff(*y));
        assert!(wins(&a, &a, 3, 3, err));
        for b in [&[1, 3, 4, 4][..], &[1, 3, 4, 9, 9], &[0, 1, 3, 4, 9]] {
            assert!(!wins(&a, b, 3, 3, err));
            assert!(!wins(b, &a, 3, 3, err));
        }
    }
    #[test]
    fn directional_motion() {
        let base = [384; 256];
        let step = std::array::from_fn(|k| if k % 2 == 0 { 400 } else { 368 });
        let partial = std::array::from_fn(|k| if k % 2 == 0 { 396 } else { 372 });
        assert_eq!(transition(&base, &step, &base, &step), (true, true));
        assert_eq!(transition(&base, &step, &base, &partial), (true, false));
        assert_eq!(transition(&base, &partial, &base, &step), (true, false));
        assert!(!transition(&base, &base, &base, &base).0);
    }
}
