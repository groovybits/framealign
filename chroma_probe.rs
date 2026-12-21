//! Offline checks for a moving color signal against locally quiet luma.
//! Neither proposed recovery nor conflict flags can change Alignment.
use super::{active, differences, Alignment, Input, Plane, Reason, LIMIT};
use crate::sadd;
use std::collections::BTreeMap;

type Pair = (usize, usize);
type Masks = [u16; 3];

fn masks(input: &Input) -> Vec<Masks> {
    // Share the regional experiment's motion criterion across all planes.
    let mut out = vec![[0; 3]; input.samples.len()];
    for plane in 0..3 {
        let frames: Vec<Plane> = input
            .samples
            .iter()
            .map(|frame| {
                std::array::from_fn(|k| {
                    let (y, x) = (k / 32, k % 32);
                    frame.local[(y / 8) * 4 + x / 8][plane][(y % 8) * 8 + x % 8]
                })
            })
            .collect();
        for (i, row) in out.iter_mut().enumerate() {
            row[plane] = active(&frames, i);
        }
    }
    out
}

#[derive(Clone, Copy)]
struct Rank {
    best: u32,
    second: u32,
    index: Option<usize>,
}
impl Rank {
    const EMPTY: Self = Self {
        best: u32::MAX,
        second: u32::MAX,
        index: None,
    };
    fn offer(&mut self, cost: u32, index: usize) {
        if cost < self.best {
            self.second = self.best;
            self.best = cost;
            self.index = Some(index);
        } else {
            self.second = self.second.min(cost);
        }
    }
    fn choice(&self, limit: u32) -> Option<usize> {
        if self.best >= self.second || self.best > limit {
            None
        } else {
            self.index
        }
    }
    fn distinct(&self) -> Option<usize> {
        // Costs in twelfths of the absolute sum over 64 samples. Require
        // a real runner-up, a one-level lead and at least a factor of two.
        let j = self.choice(4 * 64 * 12)?;
        (self.second != u32::MAX
            && self.second >= 2 * self.best
            && self.second >= self.best + 64 * 12)
            .then_some(j)
    }
}

fn picks(a: &Input, b: &Input, regions: &[Masks], why: &[Reason]) -> Vec<[Rank; 6]> {
    let mut out = vec![[Rank::EMPTY; 6]; regions.len()];
    for (i, row) in out.iter_mut().enumerate() {
        if why[i] != Reason::Ambiguous {
            continue;
        }
        let Some(h) = a.clip.hashes[i] else { continue };
        let left = &a.samples[i];
        for j in i.saturating_sub(LIMIT)..(i + LIMIT + 1).min(b.samples.len()) {
            let Some(g) = b.clip.hashes[j] else { continue };
            if (h ^ g).count_ones() > 8 {
                continue;
            }
            let right = &b.samples[j];
            let global = sadd::delta(&left.global, &right.global);
            row[0].offer((2 * global[0] + global[1] + global[2]) as u32, j);
            for (c, &mask) in regions[i].iter().enumerate() {
                if mask == 0 {
                    continue;
                }
                row[c + 1].offer(differences(left, right, mask)[5], j);
                if c == 0 {
                    continue;
                }
                let mut sum = 0;
                for k in 0..16 {
                    if mask & (1 << k) != 0 {
                        sum += sadd::delta(&left.local[k], &right.local[k])[c] as u32;
                    }
                }
                row[c + 3].offer(sum * 12 / mask.count_ones(), j);
            }
        }
    }
    out
}

// Keep only locations where changing color has a chance to resolve
// nearly identical luma. Local Y must stay within 3 RMS levels in both
// streams on both adjacent steps. This is independent of the edit labels.
fn quiet(a: &Input, i: usize, mut mask: u16) -> u16 {
    if i == 0 || i + 1 >= a.samples.len() {
        return 0;
    }
    for k in 0..16 {
        if mask & (1 << k) == 0 {
            continue;
        }
        for j in [i - 1, i + 1] {
            let delta: u32 = a.samples[i].local[k][0]
                .iter()
                .zip(a.samples[j].local[k][0])
                .map(|(&x, y)| u32::from(x.abs_diff(y)).pow(2))
                .sum();
            if delta > 64 * 9 {
                mask &= !(1 << k);
                break;
            }
        }
    }
    mask
}

#[derive(Default)]
struct Fit {
    first: i64,
    second: i64,
    cross: i64,
    lead: i64,
    trail: i64,
    residual: i64,
    cells: i64,
}
impl Fit {
    fn add(&mut self, p: i64, q: i64, z: i64) {
        self.first += p * p;
        self.second += q * q;
        self.cross += p * q;
        self.lead += p * z;
        self.trail += q * z;
        self.residual += z * z;
        self.cells += 1;
    }
    fn active(&self) -> bool {
        self.cells > 0 && self.first.min(self.second) >= 64 * self.cells
    }
    fn aligned(&self) -> bool {
        self.active()
            && 4 * self.cross > self.first + self.second
            && 16 * self.residual <= self.first.min(self.second)
            && 12 * self.lead.abs() <= self.first
            && 12 * self.trail.abs() <= self.second
    }
    fn between(&self) -> bool {
        let inside = |dot: i64, power: i64| 4 * dot >= power && 4 * dot <= 3 * power;
        self.active() && inside(self.lead, self.first) && inside(self.trail, self.second)
    }
}

fn fit(
    a: &Input,
    i: usize,
    other_i: usize,
    b: &Input,
    j: usize,
    other_j: usize,
    c: usize,
    mask: u16,
) -> Fit {
    let mut out = Fit::default();
    for k in 0..16 {
        if mask & (1 << k) == 0 {
            continue;
        }
        let x = &a.samples[i].local[k][c];
        let y = &b.samples[j].local[k][c];
        let u = &a.samples[other_i].local[k][c];
        let v = &b.samples[other_j].local[k][c];
        for t in 0..64 {
            out.add(
                i64::from(u[t]) - i64::from(x[t]),
                i64::from(y[t]) - i64::from(v[t]),
                i64::from(y[t]) - i64::from(x[t]),
            );
        }
    }
    out
}

// Is B between A and its next (or previous) state? Check the converse
// relation on the opposite side. Exchanging the inputs reverses the sign.
// For a clean center compare changes toward the same temporal neighbor.
fn inspect(a: &Input, b: &Input, i: usize, j: usize, left: Masks, right: Masks) -> (bool, i8) {
    let (mut centered, mut early, mut late) = (true, true, true);
    for c in 1..=2 {
        let mask = quiet(a, i, quiet(b, j, left[c] & right[c]));
        if mask == 0 {
            return (false, 0);
        }
        let plus = fit(a, i, i + 1, b, j, j - 1, c, mask);
        let minus = fit(a, i, i - 1, b, j, j + 1, c, mask);
        late &= plus.between();
        early &= minus.between();
        for (u, v) in [(i - 1, j - 1), (i + 1, j + 1)] {
            let mut same = fit(a, i, u, b, j, v, c, mask);
            // fit uses B minus its neighbor. Flip this change when the
            // neighbors are in the same direction in the two streams.
            same.cross = -same.cross;
            centered &= same.aligned();
        }
    }
    (centered, i8::from(late) - i8::from(early))
}

pub(super) fn probe(a: &Input, b: &Input, base: &Alignment) -> Vec<(usize, usize, u32)> {
    let (x, y) = (masks(a), masks(b));
    let (f, r) = (picks(a, b, &x, &base.left), picks(b, a, &y, &base.right));
    let mut out = BTreeMap::<Pair, u32>::new();
    for (i, row) in f.iter().enumerate() {
        let gap = base.pairs.partition_point(|p| p.0 < i);
        let fits = |j| base.pairs.partition_point(|p| p.1 < j) == gap;
        for (k, &limit) in [512, 512 * 24, 512 * 24, 512 * 24].iter().enumerate() {
            let Some(j) = row[k].choice(limit) else {
                continue;
            };
            if r[j][k].choice(limit) != Some(i) || !fits(j) {
                continue;
            }
            if k > 0 && x[i][k - 1] & y[j][k - 1] == 0 {
                continue;
            }
            *out.entry((i, j)).or_default() |= 1 << k;
        }
        let Some(j) = row[4].distinct() else { continue };
        if row[5].distinct() != Some(j)
            || r[j][4].distinct() != Some(i)
            || r[j][5].distinct() != Some(i)
            || !fits(j)
            || (1..=2).any(|c| x[i][c] & y[j][c] == 0)
        {
            continue;
        }
        let vote = out.entry((i, j)).or_default();
        *vote |= 16;
        if inspect(a, b, i, j, x[i], y[j]).0 {
            *vote |= 32
        }
    }
    let mut signs = BTreeMap::new();
    for &(i, j, _) in &base.pairs {
        let sign = inspect(a, b, i, j, x[i], y[j]).1;
        if sign != 0 {
            signs.insert((i, j), sign);
        }
    }
    for (&(i, j), sign) in &signs {
        let run =
            signs.get(&(i - 1, j - 1)) == Some(sign) && signs.get(&(i + 1, j + 1)) == Some(sign);
        out.insert((i, j), if run { 192 } else { 64 });
    }
    out.into_iter().map(|((i, j), v)| (i, j, v)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rank_rejects_one_rival_or_insufficient_margin() {
        let mut rank = Rank::EMPTY;
        rank.offer(0, 1);
        assert_eq!(rank.distinct(), None);
        rank.offer(1024, 2);
        assert_eq!(rank.distinct(), Some(1));
        rank.offer(100, 3);
        assert_eq!(rank.distinct(), None);
        rank.offer(0, 4);
        assert_eq!(rank.choice(512), None);
    }
    #[test]
    fn offset_is_signed_and_requires_both_brackets() {
        let mut f = Fit::default();
        f.add(24, 32, 12);
        assert!(f.between());
        assert!(!f.aligned());
        let mut reverse = Fit::default();
        reverse.add(-32, -24, -12);
        assert!(reverse.between());
        let mut bad = Fit::default();
        bad.add(24, -32, 12);
        assert!(!bad.between());
    }
    #[test]
    fn quiet_color_is_not_confirmation() {
        let mut f = Fit::default();
        f.add(1, 1, 0);
        assert!(!f.aligned());
        assert!(!f.between());
        f.add(-27, -26, -1);
        assert!(f.aligned());
    }

    fn synthetic(delta: i16) -> Input {
        let mut bytes = Vec::new();
        for tick in 0..3 {
            bytes.extend_from_slice(&[120; 1024]);
            for slope in [-1, 1] {
                for x in 0..1024 {
                    let sign = if x % 2 == 0 { 1 } else { -1 };
                    bytes.push((128 + sign * slope * ((tick - 1) * 32 + delta)) as u8);
                }
            }
        }
        super::super::load(&mut &bytes[..], 3, true).unwrap()
    }
    #[test]
    fn full_step_midpoint_and_boundaries() {
        let a = synthetic(0);
        let b = synthetic(16);
        let r = masks(&a)[1];
        let s = masks(&b)[1];
        assert_eq!(r[0], 0);
        assert_eq!(r[1].count_ones(), 4);
        assert_eq!(inspect(&a, &a, 1, 1, r, r), (true, 0));
        assert_eq!(inspect(&a, &b, 1, 1, r, s), (false, 1));
        assert_eq!(inspect(&b, &a, 1, 1, s, r), (false, -1));
        assert_eq!(inspect(&a, &b, 0, 0, r, s), (false, 0));
        assert_eq!(inspect(&a, &b, 2, 2, r, s), (false, 0));
        assert_eq!(inspect(&a, &b, 1, 1, r, [0, r[1], 0]), (false, 0));
    }
}
