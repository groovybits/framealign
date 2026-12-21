// SPDX-License-Identifier: LGPL-2.1-or-later
//! Independent motion-consensus recheck on a shared active picture.
use super::{Data, Model, Pair, PROBES, UNIT};

// Estimate a fractional horizontal margin independently at both ends.
// A crop followed by scaling need not remove a whole number of output pixels.
pub(super) fn refine_margin(data: &Data<'_>, mut model: Model) -> Option<Model> {
    let side = usize::from(model.crop[0] == 0);
    let center = model.crop[side];
    let mut choices = [0usize; 2];
    for (end, best) in choices.iter_mut().enumerate() {
        let mut minimum = u64::MAX;
        for margin in center - UNIT / 2..=center + UNIT / 2 {
            let mut error = 0u64;
            for n in 0..PROBES / 2 {
                let [a, b] = [side, 1 - side].map(|k| data.probe(k, end * PROBES / 2 + n, 0));
                for y in (0..data.h).step_by((data.h / 48).max(1)) {
                    for x in (0..data.w).step_by((data.w / 96).max(1)) {
                        error += u64::from(
                            a.get(x, y, margin, data.w)
                                .abs_diff(b.frame[y * data.w + x]),
                        );
                    }
                }
            }
            if error < minimum {
                minimum = error;
                *best = margin;
            }
        }
    }
    if choices[0].abs_diff(choices[1]) > UNIT / 4 {
        return None;
    }
    model.crop[side] = (choices[0] + choices[1]).div_ceil(2);
    Some(model)
}

// Rebuild compact comparison planes from the original decks. No corrected
// pixels are stored in a source deck or passed to a quality filter.
fn common_view(data: &Data<'_>, model: &Model, k: usize) -> Option<crate::features::Prepared> {
    let n = data.decks[k].times.len();
    let mut small = Vec::with_capacity(n * crate::STRIDE);
    for t in 0..n {
        for ch in 0..3 {
            let p = data.plane(k, t, ch);
            for y in 0..32 {
                for x in 0..32 {
                    let mut sum = 0u64;
                    let mut count = 0;
                    for v in y * p.height / 32..(y + 1) * p.height / 32 {
                        for u in x * p.width / 32..(x + 1) * p.width / 32 {
                            sum += u64::from(p.get(u, v, model.crop[k], data.w));
                            count += 1;
                        }
                    }
                    let mean = (sum + count / 2) / count;
                    let value = if ch == 0 {
                        ((mean.saturating_sub(16) * 255 + 109) / 219).min(255)
                    } else {
                        mean
                    };
                    small.push(value as u8);
                }
            }
        }
    }
    let config = crate::features::Config {
        refine: true,
        color: true,
        mean64: true,
        texture: false,
        context: true,
        guard_chroma: true,
    };
    crate::features::prepare(small.as_slice(), n, config).ok()
}

// Repeat the temporal, replay and color tests on the shared area, keeping
// fixed pairs only as context. These decisions cannot create a new offset.
pub(super) fn screen(data: &Data<'_>, model: &Model, fine: Vec<Pair>, fixed: &[Pair]) -> Vec<Pair> {
    use crate::align::{Alignment, Reason};
    let [Some(a), Some(b)] = [0, 1].map(|k| common_view(data, model, k)) else {
        return vec![];
    };
    let mut map = Alignment {
        pairs: fixed.iter().chain(&fine).map(|&(i, j)| (i, j, 0)).collect(),
        left: vec![Reason::Ambiguous; a.clip.grids.len()],
        right: vec![Reason::Ambiguous; b.clip.grids.len()],
        resolved_left: vec![],
    };
    map.pairs.sort_unstable();
    for &(i, j, _) in &map.pairs {
        map.left[i] = Reason::Matched;
        map.right[j] = Reason::Matched;
    }
    let mut review = crate::mixture::filter(&a.clip.grids, &b.clip.grids, &mut map, true, true);
    review.screen_exposures(&a.clip, &b.clip, &mut map);
    crate::excursion::screen(&a.clip.grids, &b.clip.grids, &mut map);
    crate::replay::screen(&a.clip, &b.clip, &a.colors, &b.colors, &mut map);
    let (Some(left), Some(right)) = (&a.track, &b.track) else {
        return vec![];
    };
    crate::chroma::screen(left, right, &mut map);
    fine.into_iter()
        .filter(|&(i, j)| {
            map.left[i] == Reason::Matched
                && map.right[j] == Reason::Matched
                && independent(data, model, i, j)
        })
        .collect()
}

// Require a quiet set of independent luma phase estimates. Cancellation
// across alternating signs cannot lower their mean square.
pub(super) fn stable(phase: &[(usize, usize, i64)]) -> bool {
    phase.len() >= 12
        && phase.iter().all(|&(_, _, v)| v.abs() < 25)
        && phase.iter().map(|&(_, _, v)| v * v).sum::<i64>() <= 100 * phase.len() as i64
}

// Nine predictors and the signed residual. Eliminate the spatial terms
// first. The final two coefficients measure separate contributions of
// the adjacent exposures, conditional on the other exposure and scale.
// Refuse underdetermined fits, including flat or one-dimensional motion.
#[derive(Default)]
struct Fit {
    moment: [[f64; 10]; 10],
}
impl Fit {
    fn add(&mut self, sample: [f64; 10]) {
        for (r, row) in self.moment.iter_mut().enumerate() {
            for k in r..10 {
                row[k] += sample[r] * sample[k];
            }
        }
    }
    fn clear(self) -> bool {
        let mut a = self.moment;
        if a[0][0] < 4096. {
            return false;
        }
        for i in 0..9 {
            if a[i][i] <= self.moment[i][i] * 1e-6 {
                return false;
            }
            // Do not certify a partial exposure from little independent motion.
            if i >= 7 && a[i][i] < 256. * self.moment[0][0] {
                return false;
            }
            for j in i + 1..9 {
                let scale = a[i][j] / a[i][i];
                for k in j..10 {
                    a[j][k] -= scale * a[i][k];
                }
            }
        }
        // Inputs to the predictors are sums of two decks. Scale each
        // coefficient back into fractions of one exposure.
        let left = 2. * a[8][9] / a[8][8];
        let right = (2. * a[7][9] - left * a[7][8]) / a[7][7];
        left.abs().max(right.abs()) < 0.005 && left.abs() + right.abs() < 0.008
    }
}

// Three scan lines suffice for the spatial derivatives. Use the same
// design matrix when swapping decks. Only the residual changes sign.
fn independent(data: &Data<'_>, m: &Model, i: usize, j: usize) -> bool {
    let decks = [0, 1].map(|k| {
        let n = [i, j][k];
        [n - 1, n, n + 1].map(|t| data.plane(k, t, 0))
    });
    let mut all = Fit::default();
    let mut detail = Fit::default();
    let w = data.w;
    let value =
        |k: usize, t: usize, x: usize, y: usize| i32::from(decks[k][t].get(x, y, m.crop[k], w));
    let sum = |t: usize, x: usize, y: usize| value(0, t, x, y) + value(1, t, x, y);
    let mut rows = vec![0; 3 * w];
    for line in 0..data.h {
        for x in 0..w {
            rows[(line % 3) * w + x] = sum(1, x, line);
        }
        if line < 2 {
            continue;
        }
        let y = line - 1;
        let at = |x: usize, y: usize| rows[(y % 3) * w + x];
        for x in 1..w - 1 {
            let c = at(x, y);
            let dx = at(x + 1, y) - at(x - 1, y);
            let dy = at(x, y + 1) - at(x, y - 1);
            let xx = at(x + 1, y) + at(x - 1, y) - 2 * c;
            let lap = xx + at(x, y + 1) + at(x, y - 1) - 2 * c;
            let sample = [
                1.,
                c as f64,
                dx as f64,
                dy as f64,
                (2. * x as f64 / (w - 1) as f64 - 1.) * dx as f64,
                lap as f64,
                xx as f64,
                (sum(2, x, y) - c) as f64,
                (sum(0, x, y) - c) as f64,
                (c - 2 * value(0, 1, x, y)) as f64,
            ];
            all.add(sample);
            if dx.abs() + dy.abs() + 2 * lap.abs() >= 96 {
                detail.add(sample);
            }
        }
    }
    all.clear() && detail.clear()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_requires_low_scatter_and_no_outlier() {
        let mut phase = [(0, 0, 0); 32];
        assert!(!stable(&phase[..11]));
        for (n, r) in phase.iter_mut().enumerate() {
            r.2 = if n % 2 == 0 { 12 } else { -12 };
        }
        assert!(!stable(&phase));
        phase.fill((0, 0, 2));
        assert!(stable(&phase));
        phase[15].2 = -25;
        assert!(!stable(&phase));
    }

    #[test]
    fn separate_light_and_sharpness_from_neighbor_exposure() {
        fn sample(left: f64, right: f64, weak: bool) -> bool {
            let mut fit = Fit::default();
            for n in 0..4096 {
                let mut row = [1.; 10];
                for (k, v) in row.iter_mut().enumerate().take(9).skip(1) {
                    *v = if n & (1 << k) != 0 { 32. } else { -32. };
                }
                if weak {
                    row[7] = row[8];
                }
                row[9] =
                    3. + row[3] * 0.07 - row[5] * 0.11 + (left * row[8] + right * row[7]) * 0.5;
                fit.add(row);
            }
            fit.clear()
        }
        assert!(sample(0., 0., false));
        assert!(!sample(0., 0., true));
        for sign in [-1., 1.] {
            assert!(!sample(0.01 * sign, 0., false));
            assert!(!sample(0., 0.01 * sign, false));
            assert!(!sample(0.0045 * sign, -0.0045 * sign, false));
        }
    }
}
