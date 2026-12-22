// SPDX-License-Identifier: LGPL-2.1-or-later
//! Withhold a recurring partial exposure only when each center independently
//! has a directional residual. Never infer a veto at a hole in the pattern.
use super::Source;

const SUPPORT: usize = 7;
const MAX_STEP: usize = 12;
const RANGE: usize = SUPPORT * MAX_STEP;

#[derive(Clone, Copy, Default)]
struct Evidence {
    slope: f64,
    strong: bool,
}

// Project the center's excess residual onto a time direction independent
// of both center pictures. Static differences and linear drifts cancel.
// Swapping inputs changes the slope's sign but cannot change its magnitude.
fn evidence(a: &[u8], b: &[u8], width: usize, height: usize) -> Evidence {
    let stride = width * height * 3 / 2;
    let (mut xx, mut xy, mut yy, mut direct) = (0., 0., 0., 0.);
    for y in (0..height).step_by(2) {
        for x in (0..width).step_by(2) {
            let pos = y * width + x;
            let sum = |p: &[u8], k: usize| {
                let u = pos + k * stride;
                i32::from(p[u])
                    + i32::from(p[u + 1])
                    + i32::from(p[u + width])
                    + i32::from(p[u + width + 1])
            };
            let (a0, a1, a2) = (sum(a, 0), sum(a, 1), sum(a, 2));
            let (b0, b1, b2) = (sum(b, 0), sum(b, 1), sum(b, 2));
            // Both signals have scale 8: a four-pixel sum and a factor of two.
            let motion = f64::from(a2 + b2 - a0 - b0);
            let residual = f64::from(2 * (b1 - a1) - (b0 - a0) - (b2 - a2));
            direct += motion * f64::from(2 * (b1 - a1));
            xx += motion * motion;
            xy += motion * residual;
            yy += residual * residual;
        }
    }
    if xx == 0. || yy == 0. {
        return Evidence::default();
    }
    let slope = xy / xx;
    let strong = xx >= (width * height / 4) as f64 * (8. * 4.) * (8. * 4.)
        // Neighbor differences can produce an apparent impulse even if
        // the centers are identical. Require independent center support.
        && direct * slope.signum() >= 0.02 * xx
        && (0.03..=0.11).contains(&slope.abs())
        && xy.abs() >= 0.15 * (xx * yy).sqrt();
    Evidence { slope, strong }
}

// The envelope covers at most 85 centers. Require quiet intervening
// measurements, not merely a series of votes at a codec's prediction period.
fn supports(window: &[Option<Evidence>], step: usize) -> bool {
    let mut sum = 0_f64;
    let (mut hits, mut noise, mut count) = (0, 0., 0);
    for (k, sample) in window.iter().enumerate() {
        if k % step == 0 {
            if let Some(e) = sample.filter(|e| e.strong) {
                if sum * e.slope < 0. {
                    return false;
                }
                sum += e.slope;
                hits += 1;
            } else if k == 0 || k + 1 == window.len() {
                return false;
            }
        } else if let Some(e) = sample {
            noise += e.slope.abs();
            count += 1;
        }
    }
    let between = (window.len() - 1) / step * (step - 1);
    hits >= SUPPORT
        && sum.abs() >= 0.04 * hits as f64
        && count * 10 >= 7 * between
        && noise * hits as f64 <= 0.6 * sum.abs() * count as f64
}

pub(super) fn find(
    [a, b]: [Source<'_>; 2],
    (w, h): (usize, usize),
    pairs: &[(usize, usize, u32)],
) -> Vec<(usize, usize)> {
    if pairs.len() < SUPPORT
        || [a, b].iter().any(|s| {
            super::dimensions(w, h, s.times.len()) != Some(s.pictures.len())
                || s.times.contains(&i64::MIN)
                || s.times.windows(2).any(|t| t[1] <= t[0])
        })
        || pairs
            .iter()
            .any(|&(i, j, _)| i >= a.times.len() || j >= b.times.len())
        || pairs
            .windows(2)
            .any(|p| p[0].0 >= p[1].0 || p[0].1 >= p[1].1)
    {
        return vec![];
    }
    let stride = w * h * 3 / 2;
    let mut samples = vec![None; a.times.len()];
    let mut rejected = vec![false; a.times.len()];
    let offset = |i: usize, j: usize| i128::from(a.times[i]) - i128::from(b.times[j]);
    for &(i, j, _) in pairs {
        if i == 0 || j == 0 || i + 1 >= a.times.len() || j + 1 >= b.times.len() {
            continue;
        }
        let delta = offset(i, j);
        if (offset(i - 1, j - 1) - delta).abs() > 2_000
            || (offset(i + 1, j + 1) - delta).abs() > 2_000
        {
            continue;
        }
        let value = evidence(
            &a.pictures[(i - 1) * stride..(i + 2) * stride],
            &b.pictures[(j - 1) * stride..(j + 2) * stride],
            w,
            h,
        );
        samples[i] = Some((j, delta, value));
    }
    for &(i, j, _) in pairs {
        let Some((_, delta, first)) = samples[i] else {
            continue;
        };
        if !first.strong {
            continue;
        }
        let mut window = [None; RANGE + 1];
        // Stop at a time jump or a path change. Missing off-phase pairs
        // count against coverage and never contribute zero-valued evidence.
        let mut length = 0;
        for (k, &sample) in samples[i..].iter().take(RANGE + 1).enumerate() {
            if let Some((other, clock, e)) = sample {
                if other != j + k || (clock - delta).abs() > 2_000 {
                    break;
                }
                window[k] = Some(e);
            }
            length += 1;
        }
        for step in 2..=MAX_STEP {
            // Allow a single interruption in eight slots. Missing and weak
            // centers never inherit the decision from the surrounding run.
            for end in [step * (SUPPORT - 1), step * SUPPORT] {
                if end >= length {
                    break;
                }
                if supports(&window[..=end], step) {
                    for k in (0..=end).step_by(step) {
                        if window[k].is_some_and(|e| e.strong) {
                            rejected[i + k] = true;
                        }
                    }
                }
            }
        }
    }
    pairs
        .iter()
        .filter(|&&(i, _, _)| rejected[i])
        .map(|&(i, j, _)| (i, j))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDE: usize = 32;
    const STRIDE: usize = SIDE * SIDE * 3 / 2;
    const N: usize = 27;

    fn frames(amount: i16) -> Vec<u8> {
        let mut buf = vec![128; STRIDE * N];
        for (k, frame) in buf.chunks_exact_mut(STRIDE).enumerate() {
            let base = [32, 56, 80, 120][k % 4];
            let delta = if k % 4 == 1 { amount } else { 0 };
            // Opposite signs of motion in the two halves.
            for (y, row) in frame[..SIDE * SIDE].chunks_exact_mut(SIDE).enumerate() {
                let value = (base + delta) as u8;
                row.fill(if y < SIDE / 2 { value } else { 230 - value });
            }
        }
        buf
    }

    fn deck<'a>(pictures: &'a [u8], times: &'a [i64]) -> Source<'a> {
        Source {
            pictures,
            times,
            thumbnails: &[],
            sound: None,
        }
    }

    fn clock() -> Vec<i64> {
        (0..N as i64).map(|k| k * 33_367).collect()
    }
    fn pairs() -> Vec<(usize, usize, u32)> {
        (0..N).map(|k| (k, k, 0)).collect()
    }
    fn targets() -> Vec<(usize, usize)> {
        (1..N).step_by(4).map(|k| (k, k)).collect()
    }

    #[test]
    fn both_donor_directions_orders_and_provenances() {
        let times = clock();
        let reference = frames(0);
        let a = deck(&reference, &times);
        let size = (SIDE, SIDE);
        for delta in [-3, 3] {
            let changed = frames(delta);
            let b = deck(&changed, &times);
            for decks in [[a, b], [b, a]] {
                let mut review = super::super::Review::default();
                let fixed = &targets()[..3];
                let result = review.screen_temporal(decks, size, fixed, &pairs());
                assert_eq!(result, targets());
                assert_eq!(review.initial_withheld, fixed);
                assert_eq!(review.phase_conflicts, targets()[3..]);
            }
        }
    }

    #[test]
    fn spacing_alone_cannot_exclude_a_clean_center() {
        let times = clock();
        let reference = frames(0);
        let mut changed = frames(3);
        changed[13 * STRIDE..14 * STRIDE].copy_from_slice(&reference[13 * STRIDE..14 * STRIDE]);
        for trial in [reference.clone(), frames(1), changed] {
            let decks = [deck(&reference, &times), deck(&trial, &times)];
            assert!(find(decks, (SIDE, SIDE), &pairs()).is_empty());
        }
    }

    #[test]
    fn no_support_across_missing_centers_clock_jumps_or_invalid_maps() {
        let times = clock();
        let reference = frames(0);
        let changed = frames(3);
        let a = deck(&reference, &times);
        let b = deck(&changed, &times);
        let size = (SIDE, SIDE);
        let mut map = pairs();
        map.remove(13);
        assert!(find([a, b], size, &map).is_empty());
        map.push((usize::MAX, 0, 0));
        assert!(find([a, b], size, &map).is_empty());
        let mut jump = times.clone();
        for t in &mut jump[12..] {
            *t += 10_000;
        }
        assert!(find([a, deck(&changed, &jump)], size, &pairs()).is_empty());
        assert!(find([a, b], (usize::MAX - 1, SIDE), &pairs()).is_empty());
        assert!(find([a, deck(&changed[1..], &times)], size, &pairs()).is_empty());
        let sparse = targets()
            .into_iter()
            .map(|(i, j)| (i, j, 0))
            .collect::<Vec<_>>();
        assert!(find([a, b], size, &sparse).is_empty());
    }

    #[test]
    fn linear_residual_and_static_motion_cancel() {
        let reference = frames(0);
        let mut other = reference.clone();
        for (i, frame) in other.chunks_exact_mut(STRIDE).enumerate() {
            for value in &mut frame[..SIDE * SIDE] {
                *value += i as u8
            }
        }
        let times = clock();
        let still = vec![100; N * STRIDE];
        for (x, y) in [(&reference, &other), (&still, &still)] {
            assert!(find([deck(x, &times), deck(y, &times)], (SIDE, SIDE), &pairs()).is_empty());
        }
    }

    #[test]
    fn neighbors_cannot_condemn_identical_centers() {
        let times = clock();
        let a = frames(0);
        let mut b = frames(3);
        for frame in b.chunks_exact_mut(STRIDE) {
            for (k, pixel) in frame[..SIDE * SIDE].iter_mut().enumerate() {
                if k < SIDE * SIDE / 2 {
                    *pixel -= 3;
                } else {
                    *pixel += 3;
                }
            }
        }
        for (i, _) in targets() {
            assert_eq!(
                a[i * STRIDE..(i + 1) * STRIDE],
                b[i * STRIDE..(i + 1) * STRIDE]
            );
        }
        assert!(find([deck(&a, &times), deck(&b, &times)], (SIDE, SIDE), &pairs()).is_empty());
    }

    #[test]
    fn skip_the_interruption_even_if_both_sides_agree() {
        let times = (0..N + 4).map(|k| k as i64 * 33_367).collect::<Vec<_>>();
        let all = (0..N + 4).map(|k| (k, k, 0)).collect::<Vec<_>>();
        let mut a = frames(0);
        let mut b = frames(3);
        for f in [&mut a, &mut b] {
            f.extend_from_within(3 * STRIDE..7 * STRIDE);
        }
        b[13 * STRIDE..14 * STRIDE].copy_from_slice(&a[13 * STRIDE..14 * STRIDE]);
        let actual = find([deck(&a, &times), deck(&b, &times)], (SIDE, SIDE), &all);
        let expected = (1..N + 4)
            .step_by(4)
            .filter(|&i| i != 13)
            .map(|i| (i, i))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
    }
}
