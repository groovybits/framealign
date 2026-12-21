//! Offline comparison of whole-picture and regional fingerprints.
//! Region decisions are proposals only. Compile this file separately.
#![allow(dead_code)]
mod align;
mod cadence;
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
use mean64::Mean64;
use refine::Clip;
use sadd::Color;
use std::f64::consts::PI;
use std::io::{self, Read, Write};

type Plane = [u8; 1024];
type Tile = Option<u64>;
type Rect = (usize, usize, usize, usize);
const HALF: [Rect; 4] = [
    (0, 0, 32, 16),
    (0, 16, 32, 16),
    (0, 0, 16, 32),
    (16, 0, 16, 32),
];
const QUAD: [Rect; 4] = [
    (0, 0, 16, 16),
    (16, 0, 16, 16),
    (0, 16, 16, 16),
    (16, 16, 16, 16),
];
const TV: [Rect; 4] = [(0, 0, 8, 8), (24, 0, 8, 8), (0, 24, 16, 8), (16, 24, 16, 8)];
const LIMIT: usize = 96;

// Reuse the same luma samples as the matcher. Repeating a sample to fill
// Mean64's 32x32 input does not read extra pixels from the original frame.
fn crop(p: &Plane, (x, y, w, h): Rect) -> Plane {
    std::array::from_fn(|k| p[(y + (k / 32) * h / 32) * 32 + x + (k % 32) * w / 32])
}
fn tile(k: usize) -> Rect {
    (k % 4 * 8, k / 4 * 8, 8, 8)
}

// Pick up to four independently moving areas per input before looking for
// corresponding pictures. Subtract the spatial mean of each change so a
// uniform fade won't rank as motion. One frame of lookahead.
fn active(frames: &[Plane], i: usize) -> u16 {
    let p = &frames[i];
    let mut scores = [0i64; 16];
    for t in [i.saturating_sub(1), (i + 1).min(frames.len() - 1)] {
        let q = &frames[t];
        for (k, score) in scores.iter_mut().enumerate() {
            let (x, y, _, _) = tile(k);
            let (mut sum, mut sq) = (0, 0);
            for v in y..y + 8 {
                for u in x..x + 8 {
                    let j = 32 * v + u;
                    let d = i64::from(p[j]) - i64::from(q[j]);
                    sum += d;
                    sq += d * d;
                }
            }
            *score = (*score).max(64 * sq - sum * sum);
        }
    }
    let mut order: [usize; 16] = std::array::from_fn(|k| k);
    order.sort_unstable_by_key(|&k| (std::cmp::Reverse(scores[k]), k));
    order
        .into_iter()
        .take(4)
        .filter(|&k| scores[k] >= 64 * 64 * 4 * 4)
        .fold(0, |mask, k| mask | (1 << k))
}

// A single high-bandwidth control: 16x16 DCT coefficients rather than
// four separate 8x8 spectra. Clear DC and threshold around their mean.
struct Basis([[f64; 32]; 16]);
impl Basis {
    fn new() -> Self {
        Self(std::array::from_fn(|k| {
            std::array::from_fn(|i| {
                let scale = if k == 0 {
                    (1f64 / 32.).sqrt()
                } else {
                    (2f64 / 32.).sqrt()
                };
                scale * (PI * k as f64 * (i as f64 + 0.5) / 32.).cos()
            })
        }))
    }
    fn wide(&self, p: &Plane) -> [u64; 4] {
        let mut tmp = [[0.; 16]; 32];
        for (r, line) in p.chunks_exact(32).enumerate() {
            for (u, basis) in self.0.iter().enumerate() {
                let dc = if u == 0 { 0. } else { f64::from(line[0]) };
                tmp[r][u] = line
                    .iter()
                    .zip(basis)
                    .map(|(&x, w)| (f64::from(x) - dc) * w)
                    .sum::<f64>();
            }
        }
        let mut band = [0f32; 256];
        for (v, basis) in self.0.iter().enumerate() {
            for u in 0..16 {
                if u + v == 0 {
                    continue;
                }
                let dc = if v == 0 { 0. } else { tmp[0][u] };
                band[v * 16 + u] = tmp
                    .iter()
                    .zip(basis)
                    .map(|(r, w)| (r[u] - dc) * w)
                    .sum::<f64>() as f32;
            }
        }
        let mean = (band.iter().map(|x| f64::from(*x)).sum::<f64>() / 256.) as f32;
        let mut bits = [0; 4];
        for (k, c) in band.into_iter().enumerate() {
            if c > mean {
                bits[k / 64] |= 1u64 << (k % 64)
            }
        }
        bits
    }
}

struct Print {
    wide: [u64; 4],
    half: [Tile; 4],
    quad: [Tile; 4],
    tv: [Tile; 4],
    local: [Tile; 16],
    active: u16,
}
fn describe(frames: &[Plane], clip: &Clip) -> Vec<Option<Print>> {
    let dct = Mean64::new();
    let basis = Basis::new();
    frames
        .iter()
        .enumerate()
        .map(|(i, p)| {
            clip.hashes[i]?;
            let get = |r| dct.hash(&crop(p, r));
            Some(Print {
                wide: basis.wide(p),
                half: HALF.map(get),
                quad: QUAD.map(get),
                tv: TV.map(get),
                local: std::array::from_fn(|k| get(tile(k))),
                active: active(frames, i),
            })
        })
        .collect()
}

// Average Hamming distance in twelfths of a bit. A pair of flat regions
// has no vote. A flat vs. textured comparison pays a half-word penalty.
const NONE: u32 = 1023;
fn distance<const N: usize>(a: &[Tile; N], b: &[Tile; N], mask: u16) -> u32 {
    let (mut count, mut cost) = (0, 0);
    for k in 0..N {
        if mask & (1 << k) == 0 {
            continue;
        }
        match (a[k], b[k]) {
            (Some(x), Some(y)) => cost += (x ^ y).count_ones(),
            (None, None) => continue,
            _ => cost += 32,
        }
        count += 1;
    }
    if count == 0 {
        NONE
    } else {
        cost * 12 / count
    }
}

#[derive(Clone, Copy)]
struct Best {
    cost: u32,
    index: Option<usize>,
}
impl Best {
    const EMPTY: Self = Self {
        cost: u32::MAX,
        index: None,
    };
    fn consider(&mut self, cost: u32, j: usize) {
        if cost < self.cost {
            self.cost = cost;
            self.index = Some(j)
        } else if cost == self.cost {
            self.index = None
        }
    }
}

// Same candidates in all comparisons, including rivals that already
// have a match. Rank each direction independently. Only report pairs on
// still ambiguous endpoints that fit between existing ordered anchors.
fn picks(
    a: &Clip,
    b: &Clip,
    x: &[Option<Print>],
    y: &[Option<Print>],
    reasons: &[Reason],
) -> Vec<[Best; 7]> {
    let mut out = vec![[Best::EMPTY; 7]; x.len()];
    for (i, p) in x.iter().enumerate() {
        if reasons[i] != Reason::Ambiguous {
            continue;
        }
        let Some(p) = p else { continue };
        for j in i.saturating_sub(LIMIT)..(i + LIMIT + 1).min(y.len()) {
            let Some(q) = &y[j] else { continue };
            let d = (a.hashes[i].unwrap() ^ b.hashes[j].unwrap()).count_ones();
            if d > 8 {
                continue;
            }
            let wide = p
                .wide
                .iter()
                .zip(q.wide)
                .map(|(a, b)| (a ^ b).count_ones())
                .sum::<u32>()
                * 3;
            let half = distance(&p.half, &q.half, 15);
            let quad = distance(&p.quad, &q.quad, 15);
            let tv = distance(&p.tv, &q.tv, 15);
            let motion = distance(&p.local, &q.local, p.active);
            // Lexicographic. Only ties use additional regions.
            let cascade = (d << 20) | (half << 10) | quad;
            for (winner, cost) in
                out[i]
                    .iter_mut()
                    .zip([12 * d, wide, half, quad, tv, motion, cascade])
            {
                winner.consider(cost, j)
            }
        }
    }
    out
}
fn evidence(
    a: &Clip,
    b: &Clip,
    x: &[Plane],
    y: &[Plane],
    base: &Alignment,
) -> Vec<(usize, usize, u16)> {
    let left = describe(x, a);
    let right = describe(y, b);
    let f = picks(a, b, &left, &right, &base.left);
    let r = picks(b, a, &right, &left, &base.right);
    let mut out = Vec::new();
    for (i, row) in f.iter().enumerate() {
        let gap = base.pairs.partition_point(|v| v.0 < i);
        let mut votes = std::collections::BTreeMap::new();
        for (k, item) in row.iter().enumerate() {
            let Some(j) = item.index else { continue };
            let other = r[j][k];
            if other.index != Some(i) || (k != 6 && item.cost.max(other.cost) > 96) {
                continue;
            }
            if k == 5 && left[i].as_ref().unwrap().active & right[j].as_ref().unwrap().active == 0 {
                continue;
            }
            if base.pairs.partition_point(|v| v.1 < j) != gap {
                continue;
            }
            *votes.entry(j).or_insert(0u16) |= 1 << k;
        }
        out.extend(votes.into_iter().map(|(j, v)| (i, j, v)));
    }
    check_runs(&mut out, x, y, base);
    out
}
// Cross-check a run of three motion votes. In blocks changing by at least
// four levels RMS on both inputs, project the centered error onto the mean
// change. Check both temporal directions separately.
fn phase(x: &[Plane], y: &[Plane], i: usize, j: usize) -> bool {
    if i == 0 || j == 0 || i + 1 >= x.len() || j + 1 >= y.len() {
        return false;
    }
    for (a, b) in [(i - 1, j - 1), (i + 1, j + 1)] {
        let (mut power, mut dot, mut shift) = (0i64, 0i64, 0i64);
        for t in 0..16 {
            let (ox, oy, _, _) = tile(t);
            let (mut u, mut v, mut z, mut uu, mut vv, mut uv, mut dz) =
                (0i64, 0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
            for r in oy..oy + 8 {
                for c in ox..ox + 8 {
                    let k = 32 * r + c;
                    let p = i64::from(x[i][k]) - i64::from(x[a][k]);
                    let q = i64::from(y[j][k]) - i64::from(y[b][k]);
                    let e = i64::from(y[j][k]) - i64::from(x[i][k]);
                    u += p;
                    v += q;
                    z += e;
                    uu += p * p;
                    vv += q * q;
                    uv += p * q;
                    dz += (p + q) * e;
                }
            }
            let (s, t) = (64 * uu - u * u, 64 * vv - v * v);
            if s.min(t) >= 64 * 64 * 16 {
                power += s + t;
                dot += 64 * uv - u * v;
                shift += 64 * dz - (u + v) * z;
            }
        }
        if 4 * dot <= power || 16 * shift.abs() > power + 2 * dot {
            return false;
        }
    }
    true
}

fn check_runs(out: &mut [(usize, usize, u16)], x: &[Plane], y: &[Plane], base: &Alignment) {
    let moving: std::collections::BTreeSet<_> = out
        .iter()
        .filter(|p| p.2 & 32 != 0)
        .map(|p| (p.0, p.1))
        .collect();
    for (i, j, v) in out.iter_mut() {
        let (i, j) = (*i, *j);
        if *v & 32 == 0
            || i == 0
            || j == 0
            || !moving.contains(&(i - 1, j - 1))
            || !moving.contains(&(i + 1, j + 1))
        {
            continue;
        }
        if !phase(x, y, i, j) {
            continue;
        }
        *v |= 128;
        let lo = base.pairs.partition_point(|p| p.0 < i.saturating_sub(12));
        if base.pairs[lo..]
            .iter()
            .take_while(|p| p.0 <= i + 12)
            .any(|&(u, w, _)| u + j == w + i)
        {
            *v |= 256;
        }
    }
}

fn load(input: &mut impl Read, n: usize) -> Result<(Clip, Vec<Color>, Vec<Plane>), String> {
    if !(1..=2048).contains(&n) {
        return Err("Invalid clip length".into());
    }
    let mut data = vec![0; n * 3072];
    input.read_exact(&mut data).map_err(|e| e.to_string())?;
    let (a, b) = features::read_planes(&data[..], n, true, true, true, true, true)?;
    let planes = data
        .chunks_exact(3072)
        .map(|p| p[..1024].try_into().unwrap())
        .collect();
    Ok((a, b, planes))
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
        let (a, x, left) = load(
            &mut input,
            usize::from(u16::from_le_bytes([head[0], head[1]])),
        )?;
        let (b, y, right) = load(
            &mut input,
            usize::from(u16::from_le_bytes([head[2], head[3]])),
        )?;
        let base = engine::compare(&a, &b, &x, &y, &setup)?.map;
        let proposed = evidence(&a, &b, &left, &right, &base);
        writeln!(out, "{:?}|{:?}", base.pairs, proposed).map_err(|e| e.to_string())?;
    }
}
#[cfg(test)]
mod region_tests {
    use super::*;

    #[test]
    fn ordering_keeps_the_strongest_even_after_ties() {
        let p = [100; 1024];
        let q = std::array::from_fn(|k| {
            let tile = (k / 256) * 4 + (k % 32) / 8;
            let d = if tile == 15 { 40 } else { 10 };
            if k % 2 == 0 {
                100 + d
            } else {
                100 - d
            }
        });
        assert_eq!(active(&[p, q], 0), (1 << 15) | 7);
        assert_eq!(active(&[p, q], 1), (1 << 15) | 7);
    }

    #[test]
    fn solid_and_uniform_fades_abstain() {
        let frames = [[15; 1024], [120; 1024], [230; 1024]];
        assert_eq!(active(&frames, 1), 0);
        assert_eq!(Mean64::new().hash(&crop(&frames[0], QUAD[1])), None);
        assert_eq!(distance(&[None; 4], &[None; 4], 15), NONE);
        assert_eq!(distance(&[Some(1); 4], &[Some(1); 4], 0), NONE);
        assert_eq!(distance(&[Some(1); 4], &[None; 4], 15), 384);
    }

    #[test]
    fn bottom_banner_is_separate_from_corners() {
        let p = [100; 1024];
        let q = std::array::from_fn(|k| {
            if k / 32 >= 24 && k % 32 < 16 && k % 2 == 0 {
                150
            } else {
                100
            }
        });
        assert_eq!(active(&[p, q], 0), (1 << 12) | (1 << 13));
        for k in [0, 1, 3] {
            assert_eq!(crop(&p, TV[k]), crop(&q, TV[k]))
        }
        assert_ne!(crop(&p, TV[2]), crop(&q, TV[2]));
    }

    #[test]
    fn resolving_ties_cannot_change_a_strict_whole_frame_win() {
        let mut best = Best::EMPTY;
        best.consider((1 << 20) | (NONE << 10) | NONE, 0);
        best.consider(2 << 20, 1);
        assert_eq!(best.index, Some(0));
        best.consider(best.cost, 2);
        assert_eq!(best.index, None);
        best.consider(1 << 20, 3);
        assert_eq!(best.index, Some(3));
    }
}

#[cfg(test)]
mod run_tests {
    use super::*;
    #[test]
    fn common_edges_and_fades() {
        let still = [110; 1024];
        let peak = std::array::from_fn(|k| if k % 2 == 0 { 150 } else { 70 });
        let weaker = std::array::from_fn(|k| if k % 2 == 0 { 140 } else { 80 });
        let a = [still, peak, still];
        let b = [still, weaker, still];
        assert!(phase(&a, &a, 1, 1));
        assert!(!phase(&a, &b, 1, 1));
        assert!(!phase(&b, &a, 1, 1));
        assert!(!phase(&a, &a, 0, 0));
        assert!(!phase(&[still; 3], &[still; 3], 1, 1));
    }
}
