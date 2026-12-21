// SPDX-License-Identifier: LGPL-2.1-or-later
//! Offline diagnostic for half-rate conversions. No matcher or quality output.
//! Supply three fast-stream pictures around an observed position, and one
//! slow-stream picture. Each picture consists of packed gray, Cb and Cr grids.
use std::io::{self, Read};

#[derive(Default, Debug, PartialEq, Eq)]
struct Estimate {
    phase_ppm: i64,
    support_milli: i64,
}

fn estimate([before, center, after]: [&[u8]; 3], slow: &[u8], w: usize, h: usize) -> Estimate {
    let area = w * h;
    assert!(matches!((w, h), (32, 32) | (128, 72)));
    assert!([before, center, after, slow]
        .iter()
        .all(|v| v.len() == 3 * area));
    let (mut dd, mut cc, mut dc, mut rd, mut rc) = (0i64, 0i64, 0i64, 0i64, 0i64);
    let mut tiles = Vec::with_capacity(area / 64);
    for tile in 0..area / 64 {
        let (x, y) = (tile % (w / 8) * 8, tile / (w / 8) * 8);
        let (mut energy, mut error) = (0, 0);
        for channel in 0..3 {
            for t in 0..64 {
                let k = channel * area + (y + t / 8) * w + x + t % 8;
                let delta = |other: &[u8]| i64::from(other[k]) - i64::from(center[k]);
                let u = delta(before);
                let v = delta(after);
                let r = delta(slow);
                let (d, c) = (v - u, v + u);
                dd += d * d;
                cc += c * c;
                dc += d * c;
                rd += r * d;
                rc += r * c;
                energy += d * d + c * c;
                error += r * r;
            }
        }
        tiles.push((energy, tile, error));
    }
    // The median residual power of the lower-motion half estimates a local
    // noise floor. It also includes motion on a full-screen pan.
    tiles.sort_unstable();
    let mut quiet: Vec<_> = tiles[..tiles.len() / 2].iter().map(|t| t.2).collect();
    quiet.sort_unstable();
    let mid = quiet.len() / 2;
    let noise = ((quiet[mid - 1] + quiet[mid]) as f64 / 384.0).max(1.0);
    // Project away the even component. For an isolated blend of fraction f
    // toward the next fast frame, r = f*(d+c)/2. Toward the previous frame
    // the sign of the d term reverses. A singular basis gives no evidence.
    let scale = cc.max(1) as i128;
    let energy = dd as i128 * scale - (dc as i128).pow(2);
    let cross = rd as i128 * scale - rc as i128 * dc as i128;
    if energy <= 0 {
        return Estimate::default();
    }
    Estimate {
        phase_ppm: (2_000_000.0 * cross as f64 / energy as f64).round() as i64,
        support_milli: (1000.0 * (cross as f64).abs()
            / (energy as f64 * scale as f64 * noise).sqrt())
        .round() as i64,
    }
}

// Keep scored pairs and unscored hints in separate calls. Caller supplies only
// observations whose clocks agree with the 2:1 step. Missing points break a run.
#[derive(Default)]
struct Run {
    last: Option<(usize, usize, i64)>,
    length: usize,
}

impl Run {
    fn offer(&mut self, i: usize, j: usize, value: &Estimate) -> Option<(usize, usize)> {
        if value.phase_ppm.unsigned_abs() < 15_625 || value.support_milli < 8_000 {
            *self = Self::default();
            return None;
        }
        let sign = value.phase_ppm.signum();
        self.length = if self.last.is_some_and(|(x, y, d)| {
            i.checked_sub(x) == Some(2) && j.checked_sub(y) == Some(1) && d == sign
        }) {
            self.length.saturating_add(1).min(5)
        } else {
            1
        };
        self.last = Some((i, j, sign));
        if self.length == 5 {
            Some((i - 4, j - 2))
        } else {
            None
        }
    }
}

fn series() -> io::Result<()> {
    use std::io::BufRead;
    let mut run = Run::default();
    for line in io::stdin().lock().lines() {
        let text = line?;
        let mut fields = text.split_whitespace();
        let mut next = || fields.next().expect("missing observation field");
        let i = next().parse().expect("fast index");
        let j = next().parse().expect("slow index");
        let phase_ppm = next().parse().expect("phase");
        let support_milli = next().parse().expect("support");
        assert!(fields.next().is_none());
        if let Some((x, y)) = run.offer(
            i,
            j,
            &Estimate {
                phase_ppm,
                support_milli,
            },
        ) {
            println!("{x} {y}");
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--series") {
        return series();
    }
    let (w, h) = match std::env::args().nth(1).as_deref() {
        Some("32") => (32, 32),
        Some("128") => (128, 72),
        _ => panic!("expected width 32 or 128"),
    };
    let fast_first = match std::env::args().nth(2).as_deref() {
        Some("fast") => true,
        Some("slow") => false,
        _ => panic!("specify the first stream as fast or slow"),
    };
    let size = 3 * w * h;
    let mut data = vec![0; 4 * size];
    let mut input = io::stdin().lock();
    while input.read(&mut data[..1])? != 0 {
        input.read_exact(&mut data[1..])?;
        let frame = |i: usize| &data[i * size..(i + 1) * size];
        let fast = std::array::from_fn(|i| frame(i + usize::from(!fast_first)));
        let result = estimate(fast, frame(if fast_first { 3 } else { 0 }), w, h);
        println!("{} {}", result.phase_ppm, result.support_milli);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_flag_supported_interiors() {
        let mut run = Run::default();
        let hits: Vec<_> = [1, 1, 1, 1, -1, -1, -1, -1, -1, -1, 0, 1, 1, 1, 1, 1]
            .into_iter()
            .enumerate()
            .filter_map(|(j, s)| {
                let i = 2 * j + usize::from(j >= 13);
                run.offer(
                    i,
                    j,
                    &Estimate {
                        phase_ppm: s * 15_625,
                        support_milli: 8000,
                    },
                )
            })
            .collect();
        assert_eq!(hits, [(12, 6), (14, 7)]);
    }

    #[test]
    fn signed_component_discards_symmetric_blur() {
        for (w, h) in [(32, 32), (128, 72)] {
            let n = w * h * 3;
            let c = vec![120; n];
            let p: Vec<_> = (0..n).map(|i| if i % 2 == 0 { 20 } else { 220 }).collect();
            let a: Vec<_> = (0..n).map(|i| if i % 4 < 2 { 20 } else { 220 }).collect();
            let blend = |x: &[u8], y: &[u8]| {
                x.iter()
                    .zip(y)
                    .map(|(&u, &v)| ((18 * 120 + u as u16 + v as u16) / 20) as u8)
                    .collect::<Vec<_>>()
            };
            let next = blend(&a, &c);
            let f = estimate([&p, &c, &a], &next, w, h);
            let r = estimate([&a, &c, &p], &next, w, h);
            assert_eq!(f.phase_ppm, 50000);
            assert_eq!(r.phase_ppm, -50000);
            assert_eq!(f.support_milli, r.support_milli);
            assert_eq!(
                estimate([&p, &c, &a], &blend(&p, &a), w, h),
                Estimate::default()
            );
        }
    }

    #[test]
    fn no_evidence_on_holds_or_one_sided_steps() {
        let a = vec![0; 3072];
        let b = vec![255; 3072];
        for x in [[&a[..], &a[..], &a[..]], [&a, &a, &b], [&b, &a, &b]] {
            assert_eq!(estimate(x, &b, 32, 32), Estimate::default());
        }
    }
}
