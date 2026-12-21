//! Offline diagnostic. Read two files of 32x32 Y, Cb, Cr planes per frame.
//! Output zero-based proposal indices and highest stage. Never feeds a scored map.
#[allow(dead_code)]
mod mean64;
use std::{collections::HashMap, env, fs};

const AREA: usize = 1024;
const SIZE: usize = 3 * AREA;
const RADIUS: usize = 96;
type Picture = [u8; SIZE];
struct Clip {
    pixels: Vec<Picture>,
    repeated: Vec<bool>,
    usable: Vec<bool>,
}

impl Clip {
    fn load(path: &str) -> Self {
        let raw = fs::read(path).expect("read thumbnails");
        assert!(!raw.is_empty() && raw.len() % SIZE == 0);
        let pixels: Vec<Picture> = raw
            .chunks_exact(SIZE)
            .map(|p| p.try_into().unwrap())
            .collect();
        let mut repeated = vec![false; pixels.len()];
        let mut usable = vec![true; pixels.len()];
        let hash = mean64::Mean64::new();
        let mut grids = HashMap::new();
        let mut full = HashMap::new();
        for (i, x) in pixels.iter().enumerate() {
            if let Some(j) = full.insert(x, i) {
                usable[j] = false;
                usable[i] = false;
            }
            if hash.hash(x[..AREA].try_into().unwrap()).is_none() {
                usable[i] = false;
                continue;
            }
            let grid: [u16; 256] = std::array::from_fn(|k| {
                let p = k / 16 * 64 + k % 16 * 2;
                [0, 1, 32, 33]
                    .into_iter()
                    .map(|d| u16::from(x[p + d]))
                    .sum()
            });
            if let Some(j) = grids.insert(grid, i) {
                repeated[j] = true;
                repeated[i] = true;
            }
        }
        Self {
            pixels,
            repeated,
            usable,
        }
    }
}

fn closest(x: &Picture, center: usize, other: &Clip) -> Option<usize> {
    let mut best = u64::MAX;
    let mut next = u64::MAX;
    let mut index = 0;
    for i in center.saturating_sub(RADIUS)..(center + RADIUS + 1).min(other.pixels.len()) {
        let cost = x
            .iter()
            .zip(&other.pixels[i])
            .map(|(&a, &b)| {
                let d = i32::from(a) - i32::from(b);
                (d * d) as u32
            })
            .sum::<u32>() as u64;
        if cost < best {
            next = best;
            best = cost;
            index = i
        } else {
            next = next.min(cost)
        }
    }
    // Count all rivals, even if they are themselves ineligible.
    (next != u64::MAX && best <= 36 * SIZE as u64 && 20 * next > 21 * best).then_some(index)
}

// Examine the most active 8x8 square in any one plane. Opposing motion
// or residuals consistent with a small temporal mixture lower the rank.
fn step(a: &Picture, b: &Picture, aa: &Picture, bb: &Picture) -> bool {
    let mut activity = 0;
    let mut ok = false;
    for cell in 0..48 {
        let p = cell / 16 * AREA + cell % 16 / 4 * 256 + cell % 4 * 8;
        let (mut e, mut dot, mut residual) = (0i64, 0i64, 0i64);
        for t in 0..64 {
            let i = p + t / 8 * 32 + t % 8;
            let dx = i64::from(aa[i]) - i64::from(a[i]);
            let dy = i64::from(bb[i]) - i64::from(b[i]);
            e += dx * dx + dy * dy;
            dot += dx * dy;
            residual += (dx + dy) * (i64::from(b[i]) - i64::from(a[i]));
        }
        if e > activity {
            activity = e;
            ok = 4 * dot >= e && 80 * residual.abs() <= e + 2 * dot;
        }
    }
    ok
}

fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(args.len(), 3);
    let a = Clip::load(&args[1]);
    let b = Clip::load(&args[2]);
    let mut proposals = Vec::new();
    for (left, right, flip) in [(&a, &b, false), (&b, &a, true)] {
        for (i, x) in left.pixels.iter().enumerate() {
            if !left.repeated[i] || !left.usable[i] {
                continue;
            }
            let Some(j) = closest(x, i, right) else {
                continue;
            };
            if !right.usable[j] || (flip && right.repeated[j]) {
                continue;
            }
            if closest(&right.pixels[j], j, left) == Some(i) {
                proposals.push(if flip { (j, i) } else { (i, j) });
            }
        }
    }
    proposals.sort_unstable();
    for &(i, j) in &proposals {
        let mut rank = 1;
        if i > 0 && j > 0 && i + 1 < a.pixels.len() && j + 1 < b.pixels.len() {
            let both = [(i - 1, j - 1), (i + 1, j + 1)];
            if both
                .iter()
                .all(|&(s, t)| step(&a.pixels[i], &b.pixels[j], &a.pixels[s], &b.pixels[t]))
            {
                rank = 2;
                if both.iter().all(|k| proposals.binary_search(k).is_ok()) {
                    rank = 3;
                }
            }
        }
        println!("{i} {j} {rank}");
    }
}
