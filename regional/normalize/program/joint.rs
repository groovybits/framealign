// SPDX-License-Identifier: LGPL-2.1-or-later
//! Check for a rounded contribution from one neighbor even when smooth
//! prediction error pulls the residual in the opposite direction.
//! Both neighbors can share edges. Fit them together, treating a 16x16
//! area as one unit when estimating the variation in the fitted step.

const TERMS: usize = 7;
type Row = [f64; TERMS];
type Matrix = [Row; TERMS];

#[derive(Default)]
struct Moments {
    gram: Matrix,
    target: Row,
}

fn dot(a: &Row, b: &Row) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

impl Moments {
    // d is twice the difference in luma, averaged over the aligned decks.
    // Each side contributes a sign term, a smooth slope and a rounded 1% step.
    fn sample(&mut self, d: [i32; 2], residual: i32) {
        if d[0].abs().max(d[1].abs()) < 16 {
            return;
        }
        let [a, b] = d.map(|v| f64::from(v) / 100.);
        let sign = d.map(|v| f64::from(v.signum()));
        let step = d.map(|v| f64::from((v + 100).div_euclid(200)));
        let row = [1., sign[0], sign[1], a, b, step[0], step[1]];
        for (i, (&x, out)) in row.iter().zip(&mut self.gram).enumerate() {
            self.target[i] += x * f64::from(residual);
            for (v, y) in out.iter_mut().zip(row) {
                *v += x * y;
            }
        }
    }

    // Solve the normal equations and obtain the donor coefficient's
    // sensitivity to each term. Abstain on singular or weakly supported data.
    fn fit(&self, key: usize) -> Option<(Row, Row)> {
        let mut a = self.gram;
        let mut beta = self.target;
        let mut direction = [0.; TERMS];
        direction[key] = 1.;
        for k in 0..TERMS {
            let pivot = a[k][k];
            if pivot < 1e-7 * self.gram[0][0].max(1.) {
                return None;
            }
            for t in &mut a[k] {
                *t /= pivot;
            }
            beta[k] /= pivot;
            direction[k] /= pivot;
            let basis = a[k];
            for (i, row) in a.iter_mut().enumerate() {
                if i == k {
                    continue;
                }
                let factor = row[k];
                for (v, x) in row.iter_mut().zip(basis) {
                    *v -= factor * x;
                }
                beta[i] -= factor * beta[k];
                direction[i] -= factor * direction[k];
            }
        }
        Some((beta, direction))
    }
}

#[derive(Default)]
pub(super) struct Regions {
    cells: Vec<Moments>,
}
impl Regions {
    pub(super) fn region(&mut self, pixels: impl Iterator<Item = ([i32; 2], i32)>) {
        let mut local = Moments::default();
        for (delta, error) in pixels {
            local.sample(delta, error);
        }
        if local.gram[0][0] > 0. {
            self.cells.push(local);
        }
    }

    pub(super) fn supports(&self, donor: usize) -> bool {
        if self.cells.len() < 16 {
            return false;
        }
        let mut total = Moments::default();
        for cell in &self.cells {
            for (dst, src) in total.gram.iter_mut().zip(&cell.gram) {
                for (a, b) in dst.iter_mut().zip(src) {
                    *a += b;
                }
            }
            for (a, b) in total.target.iter_mut().zip(cell.target) {
                *a += b;
            }
        }
        let key = 5 + donor;
        let Some((beta, influence)) = total.fit(key) else {
            return false;
        };
        // In the weaker, opposed case require at least two thirds of
        // the expected one-level jump after fitting the other neighbor.
        // A smaller step also occurred on an unaltered GOP control.
        if beta[key] <= 2. / 3. {
            return false;
        }
        // Errors in the same region may be correlated after prediction.
        // Sum each region's effect before squaring. The multiplier is an
        // empirical stability check, not a probability.
        let variance: f64 = self
            .cells
            .iter()
            .map(|cell| {
                let error = std::array::from_fn(|i| cell.target[i] - dot(&cell.gram[i], &beta));
                dot(&error, &influence).powi(2)
            })
            .sum();
        beta[key].powi(2) > 2.5f64.powi(2) * variance
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_opposing_donors_and_smooth_error() {
        for donor in 0..2 {
            let mut regions = Regions::default();
            for k in 0..48 {
                regions.region((0..256).map(|n| {
                    let a = (n * 13 + k * 11) % 201 - 100;
                    let b = (n * 19 + k * 7) % 201 - 100;
                    let steps = [a, b].map(|d: i32| (d + 50).div_euclid(100));
                    ([a * 2, b * 2], steps[donor] - a.signum() + b.signum())
                }));
            }
            assert!(regions.supports(donor));
            assert!(!regions.supports(1 - donor));
        }
    }

    #[test]
    fn correlated_neighbors_or_one_local_patch_cannot_decide() {
        let mut same = Regions::default();
        let mut patch = Regions::default();
        for k in 0..48 {
            same.region((-100..100).map(|x: i32| ([2 * x, 2 * x], (x + 50).div_euclid(100))));
            patch.region((-100..100).map(|x: i32| {
                (
                    [2 * x, (x * 7) % 180],
                    if k == 0 {
                        80 * (x + 50).div_euclid(100)
                    } else {
                        0
                    },
                )
            }));
        }
        assert!(!same.supports(0));
        assert!(!patch.supports(0));
    }
}
