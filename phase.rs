//! Experimental evidence for persistent fractional offsets in compressed blends.
//! A genuine pair can also show this pattern under heavy compression.
use crate::refine::Grid;

// A translated image can imitate motion in panning footage. Veto a
// fractional offset if a horizontal or vertical shift explains the
// residual more convincingly than the time derivative.
fn spatial(a: &Grid, b: &Grid, time_correlation: f64) -> bool {
    let level = time_correlation.abs().max(0.40);
    for step in [1, 16] {
        let (mut n, mut x, mut y, mut xx, mut yy, mut xy) = (0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
        for k in step..a.len() - step {
            if step == 1 && (k % 16 == 0 || k % 16 == 15) {
                continue;
            }
            let e = i64::from(b[k]) - i64::from(a[k]);
            let m = i64::from(a[k + step]) + i64::from(b[k + step])
                - i64::from(a[k - step])
                - i64::from(b[k - step]);
            x += e;
            y += m;
            xx += e * e;
            yy += m * m;
            xy += e * m;
            n += 1;
        }
        let e = (n * xx - x * x) as f64;
        let m = (n * yy - y * y) as f64;
        if ((n * xy - x * y) as f64).powi(2) > level * level * e * m {
            return true;
        }
    }
    false
}
// Estimate a fractional time offset with the central temporal derivative.
// Average both inputs' motion so swapping the streams flips only the sign.
// Subtract the spatial means to ignore a uniform brightness change.
fn phase(a: &[Grid], b: &[Grid], i: usize, j: usize) -> (f64, f64) {
    if i == 0 || j == 0 || i >= a.len().saturating_sub(1) || j >= b.len().saturating_sub(1) {
        return (0., 0.);
    }
    let (mut x, mut y, mut xx, mut yy, mut xy) = (0i64, 0i64, 0i64, 0i64, 0i64);
    for k in 0..a[i].len() {
        let e = i64::from(b[j][k]) - i64::from(a[i][k]);
        let m = i64::from(a[i + 1][k]) + i64::from(b[j + 1][k])
            - i64::from(a[i - 1][k])
            - i64::from(b[j - 1][k]);
        x += e;
        y += m;
        xx += e * e;
        yy += m * m;
        xy += e * m;
    }
    let n = a[i].len() as i64;
    let ee = n * xx - x * x;
    let mm = n * yy - y * y;
    let em = n * xy - x * y;
    // Each grid cell sums four pixels. The derivative spans two times on
    // two inputs. Require motion of at least four luma levels per frame.
    if mm < n * n * 64 * 64 || ee == 0 {
        return (0., 0.);
    }
    (
        4. * em as f64 / mm as f64,
        em as f64 / ((ee as f64) * (mm as f64)).sqrt(),
    )
}

// A center with strong evidence can be near the edge of a run.
// A weaker center needs support on both sides. Every neighbor is
// sampled on the same diagonal. No new frame pairs are introduced.
pub(crate) fn persistent_shift(a: &[Grid], b: &[Grid], i: usize, j: usize) -> bool {
    let (shift, corr) = phase(a, b, i, j);
    if !(0.035..=0.55).contains(&shift.abs()) || corr.abs() < 0.07 {
        return false;
    }
    if spatial(&a[i], &b[j], corr) {
        return false;
    }
    let mut flanks = [0, 0];
    let mut support = 0;
    for d in -7isize..=7 {
        if d == 0 {
            continue;
        }
        let (Some(x), Some(y)) = (i.checked_add_signed(d), j.checked_add_signed(d)) else {
            continue;
        };
        let (delta, c) = phase(a, b, x, y);
        if (0.065..=0.55).contains(&(delta * shift.signum()))
            && c.abs() >= 0.12
            && (delta - shift).abs() < 0.18
        {
            flanks[usize::from(d > 0)] += 1;
        }
        if (0.105..=0.55).contains(&(delta * shift.signum()))
            && c.abs() >= 0.2
            && (delta - shift).abs() <= 0.18
        {
            support += 1;
        }
    }
    (support >= 4 && shift.abs() >= 0.065 && corr.abs() >= 0.12)
        || (support >= 3 && flanks.iter().all(|&k| k >= 3))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sequence(delta: i32) -> Vec<Grid> {
        (0..17)
            .map(|n| {
                std::array::from_fn(|i| {
                    let sign = if ((i / 16) + (i % 16)) % 2 == 0 {
                        1
                    } else {
                        -1
                    };
                    (500 + sign * ((n - 8) * 32 + delta)) as u16
                })
            })
            .collect()
    }

    #[test]
    fn swap_flips_offset_without_changing_decision() {
        let (a, b) = (sequence(0), sequence(8));
        assert_eq!(phase(&a, &b, 8, 8), (0.25, 1.0));
        assert_eq!(phase(&b, &a, 8, 8), (-0.25, -1.0));
        assert!(persistent_shift(&a, &b, 8, 8));
        assert!(persistent_shift(&b, &a, 8, 8));
    }

    #[test]
    fn uniform_brightness_is_neutral() {
        let a = sequence(0);
        let b: Vec<_> = a.iter().map(|f| f.map(|x| x + 20)).collect();
        for n in 0..a.len() {
            assert_eq!(phase(&a, &b, n, n), (0., 0.));
            assert!(!persistent_shift(&a, &b, n, n));
        }
    }

    #[test]
    fn one_residual_has_no_surrounding_support() {
        let a = sequence(0);
        let mut b = a.clone();
        b[8] = sequence(8)[8];
        assert_eq!(phase(&a, &b, 8, 8), (0.25, 1.0));
        assert!(!persistent_shift(&a, &b, 8, 8));
    }

    #[test]
    fn a_translation_accounts_for_the_residual() {
        let a: Grid = std::array::from_fn(|k| 100 + (k as u16 % 16).pow(2));
        let b: Grid = std::array::from_fn(|k| 100 + (1 + k as u16 % 16).pow(2));
        assert!(spatial(&a, &b, 0.3));
        assert!(spatial(&b, &a, -0.3));
    }

    #[test]
    fn unequal_stream_bounds_are_safe() {
        let (a, b) = (sequence(0), sequence(8));
        for (i, j) in [(0, 2), (4, 0), (17, 7), (15, 16), (16, 8), (7, 20)] {
            assert!(!persistent_shift(&a, &b, i, j));
        }
        assert!(!persistent_shift(&[], &b, 0, 1));
    }
}
