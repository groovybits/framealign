// SPDX-License-Identifier: LGPL-2.1-or-later
//! A 1% donor changes an 8-bit value by one level once the difference
//! crosses about 50. Look for that step after removing a smooth trend
//! from spatial resampling and unequal compression. Only veto additions.
use super::{Data, Model, Pair};

// Contrast in half-levels on the average of both pictures, [10,90).
// Fixed storage regardless of resolution. Keep enough detail to fit the
// signed residual, and its variance, independently for each direction.
#[derive(Clone, Copy, Default)]
struct Bin {
    n: f64,
    sum: f64,
    square: f64,
}
#[derive(Default)]
struct Line {
    offset: f64,
    slope: f64,
}

struct Step([Bin; 160]);
impl Step {
    fn add(&mut self, delta: i32, residual: i32) {
        let contrast = delta.unsigned_abs() as usize;
        if (20..180).contains(&contrast) {
            let value = f64::from(delta.signum() * residual);
            let b = &mut self.0[contrast - 20];
            b.n += 1.;
            b.sum += value;
            b.square += value * value;
        }
    }

    fn detected(&self) -> bool {
        // Regress both the residual and the predicted step against an
        // intercept and a slope. A plain contrast-dependent error should
        // not look like a discontinuity.
        let (mut n, mut sx, mut sxx, mut sy, mut sxy, mut high, mut upper_x) =
            (0., 0., 0., 0., 0., 0., 0.);
        for (i, b) in self.0.iter().enumerate() {
            let x = i as f64 - 80.;
            n += b.n;
            sx += b.n * x;
            sxx += b.n * x * x;
            sy += b.sum;
            sxy += b.sum * x;
            if i >= 80 {
                high += b.n;
                upper_x += b.n * x;
            }
        }
        let spread = n * sxx - sx * sx;
        if high < 256. || n - high < 256. || spread <= 0. {
            return false;
        }
        let fit = |sum, product| {
            let slope = (n * product - sx * sum) / spread;
            Line {
                offset: (sum - sx * slope) / n,
                slope,
            }
        };
        let y = fit(sy, sxy);
        let jump = fit(high, upper_x);
        let (mut dot, mut energy, mut noise) = (0., 0., 0.);
        for (i, b) in self.0.iter().enumerate() {
            let x = i as f64 - 80.;
            let p = f64::from(u8::from(i >= 80)) - jump.offset - jump.slope * x;
            let expected = y.offset + y.slope * x;
            dot += p * (b.sum - expected * b.n);
            energy += p * p * b.n;
            noise += p * p * (b.square - 2. * expected * b.sum + expected * expected * b.n).max(0.);
        }
        // Demand a positive step of at least half a level and broad
        // support. This empirical noise ratio is not a significance test.
        energy >= 64. && dot > 0.5 * energy && dot * dot > 18. * 18. * noise
    }
}

pub(super) fn suspect(data: &Data<'_>, m: &Model, (i, j): Pair, map: &[usize]) -> bool {
    let [Some(lo), Some(hi)] = [j.checked_sub(1), (j + 1 < map.len()).then_some(j + 1)] else {
        return false;
    };
    if map[lo] + 1 != i || map[hi] != i + 1 {
        return false;
    }
    let planes = [lo, j, hi].map(|t| [data.plane(0, map[t], 0), data.plane(1, t, 0)]);
    let mut votes = [Step([Bin::default(); 160]), Step([Bin::default(); 160])];
    // Limit work and keep the accumulated evidence comparable for HD.
    let stride = (data.w / 704).max((data.h / 480).max(1));
    for y in (0..data.h * 3 / 4).step_by(stride) {
        for x in (0..data.w).step_by(stride) {
            let at = |t: usize, k: usize| i32::from(planes[t][k].get(x, y, m.crop[k], data.w));
            let (a, b) = (at(1, 0), at(1, 1));
            for (vote, t) in votes.iter_mut().zip([0, 2]) {
                vote.add(at(t, 0) + at(t, 1) - a - b, b - a);
            }
        }
    }
    votes.iter().any(Step::detected)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounded_transition_separates_from_smooth_bias() {
        for (amplitude, expected) in [(1, true), (0, false), (-1, false)] {
            let mut s = Step([Bin::default(); 160]);
            for x in 10..90 {
                for sign in [-1, 1] {
                    for noise in -2..=2 {
                        for _ in 0..32 {
                            let r = amplitude * i32::from(x >= 50) + 2 + x / 10 + noise;
                            s.add(2 * x * sign, sign * r);
                        }
                    }
                }
            }
            assert_eq!(s.detected(), expected);
        }
    }
    #[test]
    fn sparse_or_two_level_patterns_cannot_establish_a_step() {
        let mut s = Step([Bin::default(); 160]);
        for x in 10..90 {
            s.add(2 * x, i32::from(x >= 50));
        }
        assert!(!s.detected());
        let mut s = Step([Bin::default(); 160]);
        for _ in 0..10000 {
            s.add(60, 0);
            s.add(100, 1);
        }
        assert!(!s.detected());
    }
}
