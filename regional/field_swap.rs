// SPDX-License-Identifier: LGPL-2.1-or-later
//! Research for completed, equally timed files. A run of adjacent
//! exchanges is a reason to ask the matcher again, never a match by itself.
use super::{dimensions, Pass, Source, STRIDE};
use crate::Pair;
use std::collections::HashSet;

const MAX: usize = 300;
const PIXEL_BUDGET: usize = 12 * 1024 * 1024;
const WHOLE: usize = 9;
type Cost = [u32; 10];
type Link = (usize, usize, u32);

fn eligible(s: [Source<'_>; 2], w: usize, h: usize) -> bool {
    let n = s[0].times.len();
    if !(6..=MAX).contains(&n)
        || w < 96
        || h < 72
        || w % 8 != 0
        || h % 8 != 0
        || w.checked_mul(h)
            .and_then(|p| p.checked_mul(n))
            .map_or(true, |p| p > PIXEL_BUDGET)
        || s.iter().any(|v| {
            v.sound.is_some()
                || v.times.len() != n
                || v.thumbnails.len() != n * STRIDE
                || dimensions(w, h, n) != Some(v.pictures.len())
                || v.times.contains(&i64::MIN)
        })
    {
        return false;
    }
    let [a, b] = s.map(|v| v.times);
    // Regular 50, 59.94 or 60 fields/s, including millisecond containers.
    let step = |t: &[i64]| i128::from(t[1]) - i128::from(t[0]);
    let mut lo = i128::MAX;
    let mut hi = 0;
    for t in [a, b].iter().flat_map(|v| v.windows(2)) {
        lo = lo.min(step(t));
        hi = hi.max(step(t));
    }
    lo >= 16000
        && hi <= 20000
        && hi - lo <= 1000
        && a.iter().zip(b).all(|(&x, &y)| {
            (i128::from(x) - i128::from(a[0]) - i128::from(y) + i128::from(b[0])).abs() <= 1000
        })
}

fn cost(left: &[u8], right: &[u8], w: usize, h: usize) -> Cost {
    let mut out = [0; 10];
    for y in 0..h {
        let row = y * 3 / h;
        for (column, (start, end)) in [(0, w / 3), (w / 3, w - w / 3), (w - w / 3, w)]
            .into_iter()
            .enumerate()
        {
            let range = y * w + start..y * w + end;
            out[row * 3 + column] += left[range.clone()]
                .iter()
                .zip(&right[range])
                .map(|(x, y)| u32::from(x.abs_diff(*y)))
                .sum::<u32>();
        }
    }
    out[WHOLE] = out[..WHOLE].iter().sum();
    out
}

// Two lowest costs in each row and column. Strict comparison with the
// runner-up eliminates ties, including equal neighboring pictures.
#[derive(Clone, Copy)]
struct Best(Cost, Cost);
impl Best {
    fn push(&mut self, c: Cost) {
        for (k, d) in c.into_iter().enumerate() {
            self.1[k] = self.1[k].min(self.0[k].max(d));
            self.0[k] = self.0[k].min(d);
        }
    }
}
fn find(s: [Source<'_>; 2], w: usize, h: usize) -> Vec<Option<[u32; 2]>> {
    let n = s[0].times.len();
    let stride = w * h * 3 / 2;
    let mut rows = vec![Best([u32::MAX; 10], [u32::MAX; 10]); n];
    let mut cols = rows.clone();
    let mut off = vec![[[0; 10]; 2]; n - 1];
    for (i, a) in s[0].pictures.chunks_exact(stride).enumerate() {
        for j in i.saturating_sub(2)..(i + 3).min(n) {
            let c = cost(a, &s[1].pictures[j * stride..], w, h);
            rows[i].push(c);
            cols[j].push(c);
            if i.abs_diff(j) == 1 {
                off[i.min(j)][usize::from(i > j)] = c;
            }
        }
    }
    let mut raw = vec![None; n - 1];
    for (i, [x, y]) in off.into_iter().enumerate() {
        let wins = |k: usize| {
            x[k] < rows[i].1[k]
                && x[k] < cols[i + 1].1[k]
                && y[k] < rows[i + 1].1[k]
                && y[k] < cols[i].1[k]
        };
        if wins(WHOLE)
            && (0..9usize).any(|k| {
                wins(k)
                    && (k + 1..9)
                        .any(|l| wins(l) && (k / 3).abs_diff(l / 3) + (k % 3).abs_diff(l % 3) >= 2)
            })
        {
            raw[i] = Some([x[WHOLE], y[WHOLE]]);
        }
    }
    let mut stable = vec![None; n - 1];
    for k in 0..n - 5 {
        if [k, k + 2, k + 4].iter().all(|&i| raw[i].is_some()) {
            for i in [k, k + 2, k + 4] {
                stable[i] = raw[i];
            }
        }
    }
    stable
}

// Remove a frame-wide level shift, then ask whether most remaining
// squared error lies in one small neighborhood. Inspect all three planes
// independently. Opposite signs cannot cancel in this measurement.
fn unreliable(a: &[u8], b: &[u8], w: usize, h: usize, step: usize) -> bool {
    let diff = a
        .iter()
        .zip(b)
        .map(|(&x, &y)| i64::from(x) - i64::from(y))
        .sum::<i64>();
    let size = (w * h) as i64;
    if diff.abs() > 14 * size {
        return true;
    }
    let level = (diff + diff.signum() * (size / 2)) / size;
    let mut inliers = 0usize;
    let nx = w / step;
    let mut blocks = vec![0u64; nx * (h / step)];
    for y in 0..h {
        for x in 0..w {
            let k = y * w + x;
            let d = i64::from(a[k]) - i64::from(b[k]) - level;
            inliers += usize::from(d.abs() <= 2);
            blocks[(y / step) * nx + x / step] += (d * d) as u64;
        }
    }
    // When most co-located samples cannot agree within two levels,
    // a small new mark can be indistinguishable from reconstruction noise.
    if inliers * 2 <= a.len() {
        return true;
    }
    let total = blocks.iter().sum::<u64>();
    if total < (4 * step * step) as u64 {
        return false;
    }
    (0..h / step - 2).any(|y| {
        (0..nx - 2).any(|x| {
            let local = (y..y + 3)
                .map(|r| blocks[r * nx + x..r * nx + x + 3].iter().sum::<u64>())
                .sum::<u64>();
            2 * local > total
        })
    })
}

fn consistent(a: &[u8], b: &[u8], w: usize, h: usize) -> bool {
    let y = w * h;
    [(0, y, 1), (y, y + y / 4, 2), (y + y / 4, y + y / 2, 2)]
        .into_iter()
        .all(|(start, end, scale)| {
            !unreliable(
                &a[start..end],
                &b[start..end],
                w / scale,
                h / scale,
                8 / scale,
            )
        })
}

// Swap one input at a time. Preserve the clocks at their original slots,
// then undo the permutation before comparing the two sets of answers.
fn review(
    s: [Source<'_>; 2],
    w: usize,
    h: usize,
    order: &[usize],
    side: usize,
) -> Option<Vec<Link>> {
    let rearrange = |buf: &[u8], stride: usize| {
        let mut out = Vec::with_capacity(buf.len());
        for &k in order {
            out.extend_from_slice(&buf[k * stride..(k + 1) * stride]);
        }
        out
    };
    let pixels = rearrange(s[side].pictures, w * h * 3 / 2);
    let thumbs = rearrange(s[side].thumbnails, STRIDE);
    let mut views = s;
    views[side].pictures = &pixels;
    views[side].thumbnails = &thumbs;
    let mut out = vec![Pair::default(); order.len()];
    let mut stats = [0; 8];
    let pass = Pass {
        sources: views,
        width: w,
        height: h,
        shared: false,
        stats: &mut stats,
        try_swaps: false,
    };
    let count = crate::compare(
        views[0].thumbnails,
        views[1].thumbnails,
        views.map(|v| v.times),
        126,
        &mut out,
        None,
        None,
        Some(pass),
    )
    .ok()?;
    let mut links = Vec::with_capacity(count);
    for p in &out[..count] {
        let mut ij = [p.reference as usize, p.candidate as usize];
        ij[side] = order[ij[side]];
        links.push((ij[0], ij[1], p.distance));
    }
    links.sort_unstable();
    Some(links)
}

/// Return only noncrossing additions for a completed file. This optional
/// research pass cannot override the caller's existing warnings or locks.
pub fn swapped(s: [Source<'_>; 2], (w, h): (usize, usize), fixed: &[Link]) -> Vec<Link> {
    if !eligible(s, w, h) {
        return vec![];
    }
    let n = s[0].times.len();
    let mut order: Vec<_> = (0..n).collect();
    let hits = find(s, w, h);
    let mut proposals = Vec::new();
    for (k, v) in hits.into_iter().enumerate() {
        let Some([x, y]) = v else { continue };
        if order[k] != k {
            return vec![];
        }
        order.swap(k, k + 1);
        if x == y {
            continue;
        }
        let (i, j) = if x < y { (k, k + 1) } else { (k + 1, k) };
        if fixed
            .iter()
            .all(|&(p, q, _)| (i < p && j < q) || (i > p && j > q))
        {
            proposals.push((i, j));
        }
    }
    if proposals.is_empty() {
        return vec![];
    }
    let stride = w * h * 3 / 2;
    let duplicate = s.map(|src| {
        let mut once = HashSet::new();
        let mut repeated = HashSet::new();
        for frame in src.pictures.chunks_exact(stride) {
            if !once.insert(frame) {
                repeated.insert(frame);
            }
        }
        repeated
    });
    let Some(first) = review(s, w, h, &order, 0) else {
        return vec![];
    };
    let Some(second) = review(s, w, h, &order, 1) else {
        return vec![];
    };
    proposals
        .into_iter()
        .filter_map(|(i, j)| {
            let k = first
                .binary_search_by_key(&(i, j), |&(p, q, _)| (p, q))
                .ok()?;
            let pair = first[k];
            if second.binary_search(&pair).is_err() {
                return None;
            }
            let a = &s[0].pictures[i * stride..(i + 1) * stride];
            let b = &s[1].pictures[j * stride..(j + 1) * stride];
            (!duplicate[0].contains(a) && !duplicate[1].contains(b) && consistent(a, b, w, h))
                .then_some(pair)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 128;
    const H: usize = 96;
    const Y: usize = W * H;
    const FRAME: usize = Y * 3 / 2;

    // Each 32x32 cell has its own texture and maps to a 4x3 luma patch.
    // Only alternate pictures acquire a one-level offset in the second view.
    struct Deck {
        pixels: Vec<u8>,
        thumbs: Vec<u8>,
        times: Vec<i64>,
    }
    impl Deck {
        fn new(ids: &[usize], shift: bool) -> Self {
            let mut pixels = vec![128; FRAME * ids.len()];
            let mut thumbs = vec![128; STRIDE * ids.len()];
            for (slot, &id) in ids.iter().enumerate() {
                let mut z = (id + 1) as u32;
                for tile in 0..1024 {
                    z = z.wrapping_mul(1664525).wrapping_add(1013904223);
                    let value = 32 + (z >> 25) as u8 + u8::from(shift && id % 2 == 1);
                    thumbs[slot * STRIDE + tile] = value;
                    let pos = slot * FRAME + tile / 32 * 3 * W + tile % 32 * 4;
                    for row in 0..3 {
                        pixels[pos + row * W..pos + row * W + 4].fill(value);
                    }
                }
            }
            let times = (0..ids.len())
                .map(|i| (i as i64 * 1001000 + 30) / 60)
                .collect();
            Self {
                pixels,
                thumbs,
                times,
            }
        }

        fn view(&self) -> Source<'_> {
            Source {
                pictures: &self.pixels,
                thumbnails: &self.thumbs,
                times: &self.times,
                sound: None,
            }
        }
    }

    #[test]
    fn accepts_fractional_cadence_and_large_independent_clock_origins() {
        let d = Deck::new(&[0, 1, 2, 3, 4, 5], false);
        let mut b = d.view();
        let base = i64::MAX - 100_000;
        let late = d
            .times
            .iter()
            .map(|t| base + (*t + 500) / 1000 * 1000)
            .collect::<Vec<_>>();
        b.times = &late;
        let early = d
            .times
            .iter()
            .map(|t| i64::MIN + 1 + *t)
            .collect::<Vec<_>>();
        let mut a = d.view();
        a.times = &early;
        assert!(eligible([a, b], W, H));
        for period in [16_000, 20_000] {
            let clock = (0..6).map(|i| period * i).collect::<Vec<_>>();
            let fixed = Source {
                times: &clock,
                ..d.view()
            };
            assert!(eligible([fixed, fixed], W, H));
        }
    }

    #[test]
    fn rejects_irregular_missing_or_diverging_clocks() {
        let d = Deck::new(&[0, 1, 2, 3, 4, 5], false);
        let a = d.view();
        for times in [
            [0, 16683, 33367, 50050, 66733, i64::MIN],
            [0, 16683, 33367, 33367, 66733, 83417],
            [0, 16683, 33367, 50050, 66733, 60000],
            [0, 16000, 32000, 48000, 64000, 80000],
            [0, 17000, 34000, 51000, 68000, 86000],
            [0, 15999, 31998, 47997, 63996, 79995],
            [0, 20001, 40002, 60003, 80004, 100005],
        ] {
            let b = Source { times: &times, ..a };
            assert!(!eligible([a, b], W, H), "{times:?}");
            assert!(!eligible([b, a], W, H));
        }
    }

    #[test]
    fn invalid_layouts_and_audio_stop_before_indexing() {
        let d = Deck::new(&[0, 1, 2, 3, 4, 5], false);
        let a = d.view();
        for b in [
            Source {
                pictures: &a.pictures[1..],
                ..a
            },
            Source {
                thumbnails: &a.thumbnails[1..],
                ..a
            },
            Source {
                times: &a.times[1..],
                ..a
            },
            Source {
                sound: Some((&[0.0], 0)),
                ..a
            },
        ] {
            assert!(!eligible([a, b], W, H));
            assert!(swapped([b, a], (W, H), &[]).is_empty());
        }
        for (w, h) in [(88, 72), (96, 64), (98, 72), (96, 74)] {
            let pixels = vec![128; w * h * 9];
            let invalid = Source {
                pictures: &pixels,
                ..a
            };
            assert!(!eligible([invalid; 2], w, h));
        }
        assert!(!eligible([a; 2], usize::MAX - 7, H));
        let min = vec![128; 96 * 72 * 9];
        assert!(eligible(
            [Source {
                pictures: &min,
                ..a
            }; 2],
            96,
            72
        ));
        let short = Deck::new(&[0, 1, 2, 3, 4], false);
        assert!(!eligible([short.view(); 2], W, H));
    }

    #[test]
    fn local_errors_in_any_plane_include_borders_and_opposite_signs() {
        let original = vec![128; FRAME];
        for (start, w, h, step) in [
            (0, W, H, 8),
            (Y, W / 2, H / 2, 4),
            (Y + Y / 4, W / 2, H / 2, 4),
        ] {
            for (x, y) in [(0, 0), (w / 2, h / 2), (w - step, h - step)] {
                let mut changed = original.clone();
                for j in 0..step {
                    let k = start + (y + j) * w + x;
                    changed[k..k + step].fill(if j % 2 == 0 { 130 } else { 126 });
                }
                assert!(!consistent(&original, &changed, W, H), "{start} {x} {y}");
                assert!(!consistent(&changed, &original, W, H));
            }
        }
    }

    #[test]
    fn uniform_level_cap_and_noisy_centers_apply_per_plane() {
        let base = vec![128; FRAME];
        for (start, len) in [(0, Y), (Y, Y / 4), (Y + Y / 4, Y / 4)] {
            let mut b = base.clone();
            let plane = &mut b[start..start + len];
            plane.fill(142);
            assert!(consistent(&base, &b, W, H) && consistent(&b, &base, W, H));
            b[start..start + len].fill(143);
            assert!(!consistent(&base, &b, W, H) && !consistent(&b, &base, W, H));
            for (noise, expected) in [(2, true), (3, false)] {
                for (k, p) in b[start..start + len].iter_mut().enumerate() {
                    *p = if k % 2 == 0 { 134 + noise } else { 134 - noise };
                }
                assert_eq!(consistent(&base, &b, W, H), expected);
            }
        }
    }

    #[test]
    fn a_single_corner_or_two_adjacent_regions_cannot_certify_a_run() {
        let mut a = Deck::new(&[0, 1, 2, 3, 4, 5], false);
        let mut b = Deck::new(&[1, 0, 3, 2, 5, 4], true);
        for d in [&mut a, &mut b] {
            for frame in d.pixels.chunks_exact_mut(FRAME) {
                for (y, row) in frame[..Y].chunks_exact_mut(W).enumerate() {
                    if y >= H / 3 {
                        row.fill(128)
                    } else {
                        row[W - W / 3..].fill(128)
                    }
                }
            }
        }
        assert!(find([a.view(), b.view()], W, H).iter().all(Option::is_none));
    }

    #[test]
    fn requires_three_reciprocal_exchanges_and_a_unique_direction() {
        let a = Deck::new(&[0, 1, 2, 3, 4, 5], false);
        for ids in [[1, 0, 3, 2, 4, 5], [1, 0, 3, 2, 5, 5], [1, 0, 2, 3, 5, 4]] {
            let b = Deck::new(&ids, true);
            assert!(find([a.view(), b.view()], W, H).iter().all(Option::is_none));
        }
        let tied = Deck::new(&[1, 0, 3, 2, 5, 4], false);
        let s = [a.view(), tied.view()];
        assert_eq!(
            find(s, W, H),
            [Some([0, 0]), None, Some([0, 0]), None, Some([0, 0])]
        );
        assert!(swapped(s, (W, H), &[]).is_empty());
    }

    #[test]
    fn distant_duplicate_vetoes_both_copies_but_leaves_unique_exchanges() {
        let a = Deck::new(&[0, 1, 2, 3, 4, 5, 6, 7, 0, 9], false);
        let b = Deck::new(&[1, 0, 3, 2, 5, 4, 7, 6, 9, 0], true);
        let s = [a.view(), b.view()];
        assert_eq!(find(s, W, H).iter().flatten().count(), 5);
        let hits = swapped(s, (W, H), &[]);
        assert_eq!(
            hits.iter().map(|v| (v.0, v.1)).collect::<Vec<_>>(),
            [(2, 3), (4, 5), (6, 7)]
        );
    }

    #[test]
    fn strict_majority_is_required_for_a_noisy_plane() {
        let a = vec![128; Y];
        let mut b = vec![128; Y];
        for group in b.chunks_exact_mut(4) {
            group[0] = 131;
            group[1] = 125;
        }
        assert!(unreliable(&a, &b, W, H, 8));
        b[0] = 128;
        assert!(!unreliable(&a, &b, W, H, 8));
    }

    #[test]
    fn reciprocal_replay_is_symmetric_and_preserves_locks() {
        let a = Deck::new(&[0, 1, 2, 3, 4, 5, 6, 7], false);
        let b = Deck::new(&[1, 0, 3, 2, 5, 4, 7, 6], true);
        let s = [a.view(), b.view()];
        let forward = swapped(s, (W, H), &[]);
        let reverse = swapped([s[1], s[0]], (W, H), &[]);
        assert_eq!(
            forward.iter().map(|v| (v.0, v.1)).collect::<Vec<_>>(),
            [(0, 1), (2, 3), (4, 5), (6, 7)]
        );
        assert_eq!(
            forward,
            reverse
                .iter()
                .map(|&(i, j, d)| (j, i, d))
                .collect::<Vec<_>>()
        );
        let locks = [(1, 0, 0), (3, 3, 0), (4, 6, 0)];
        assert_eq!(swapped(s, (W, H), &locks), forward[3..]);
    }
}
