//! Recover a level change only when the original color planes already
//! identify the pictures. Never change the prepared frames or their scores.
use crate::{align::Alignment, features::Prepared, hash::SIDE};
use std::collections::HashMap;

const PLANE: usize = SIDE * SIDE;
const BYTES: usize = 3 * PLANE;
const RUN: usize = 2 * crate::recovery::RUN;
type Pair = (usize, usize, u32);

fn chroma(clip: &Prepared) -> HashMap<&[u8], Option<usize>> {
    let mut once = HashMap::new();
    for (i, tile) in clip.thumbnails.chunks_exact(BYTES).enumerate() {
        once.entry(&tile[PLANE..])
            .and_modify(|x| *x = None)
            .or_insert(Some(i));
    }
    once
}

fn y(clip: &Prepared, i: usize) -> &[u8] {
    &clip.thumbnails[i * BYTES..i * BYTES + PLANE]
}

// Fit a single gain and offset, excluding clipped samples. Learn on
// alternating pictures and require the fit to predict the other half.
// Clipping is directional, so try both directions independently.
fn predicts(a: &Prepared, b: &Prepared, run: &[Pair], reverse: bool) -> bool {
    let samples = |&(i, j, _): &Pair| {
        let (x, y) = (y(a, i), y(b, j));
        let (src, dst) = if reverse { (y, x) } else { (x, y) };
        src.iter()
            .zip(dst)
            .map(|(&p, &q)| (f64::from(p), f64::from(q)))
    };
    for phase in 0..2 {
        let (mut n, mut sx, mut sy, mut xx, mut xy) = (0., 0., 0., 0., 0.);
        for (x, y) in run.iter().skip(phase).step_by(2).flat_map(samples) {
            if x > 0. && x < 255. && y > 0. && y < 255. {
                n += 1.;
                sx += x;
                sy += y;
                xx += x * x;
                xy += x * y;
            }
        }
        let variance = n * xx - sx * sx;
        if n < (run.len() * PLANE / 4) as f64 || variance < 4. * n * n {
            return false;
        }
        let gain = (n * xy - sx * sy) / variance;
        if !(0.5..=2.).contains(&gain) {
            return false;
        }
        let offset = (sy - gain * sx) / n;
        for pair in run.iter().skip(1 - phase).step_by(2) {
            let (mut before, mut after) = (0., 0.);
            for (x, y) in samples(pair) {
                let residual = (gain * x + offset).clamp(0., 255.) - y;
                if residual.abs() > 16. {
                    return false;
                }
                after += residual * residual;
                before += (x - y) * (x - y);
            }
            // Require a material shift, at least a twofold reduction in
            // RMS error and at most two levels of residual RMS per frame.
            if before <= (4 * PLANE) as f64 || after * 4. >= before || after > (4 * PLANE) as f64 {
                return false;
            }
        }
    }
    true
}

pub(crate) fn recover(
    [a, b]: [&Prepared; 2],
    [ta, tb]: [&[i64]; 2],
    map: &mut Alignment,
    cutoff: u32,
) {
    for (clip, t, side) in [(a, ta, &map.left), (b, tb, &map.right)] {
        if !(RUN..=crate::features::FILE_CHECK_LIMIT).contains(&t.len())
            || clip.thumbnails.len() != BYTES * t.len()
            || clip.clip.hashes.len() != t.len()
            || side.len() != t.len()
            || t[0] == i64::MIN
            || t.windows(2).any(|w| w[0] >= w[1])
        {
            return;
        }
    }
    let (left, right) = (chroma(a), chroma(b));
    let mut links = Vec::new();
    for (key, i) in left {
        let (Some(i), Some(&Some(j))) = (i, right.get(key)) else {
            continue;
        };
        let (Some(x), Some(y)) = (a.clip.hashes[i], b.clip.hashes[j]) else {
            continue;
        };
        let bits = (x ^ y).count_ones();
        if bits <= cutoff {
            links.push((i, j, bits));
        }
    }
    links.sort_unstable();
    // Reject reordered proposals, including crossings with existing locks.
    // Existing pairs may support a run but will never be replaced.
    let mut order = links.clone();
    order.extend_from_slice(&map.pairs);
    order.sort_unstable();
    order.dedup_by_key(|p| (p.0, p.1));
    if order
        .windows(2)
        .any(|w| w[0].0 >= w[1].0 || w[0].1 >= w[1].1)
    {
        return;
    }
    let mut rows = links.as_slice();
    while let Some(&(i, j, _)) = rows.first() {
        let mut n = 1;
        while let Some(&(x, y, _)) = rows.get(n) {
            if x != i + n || y != j + n {
                break;
            }
            let step = (i128::from(ta[x]) - i128::from(ta[x - 1]))
                .min(i128::from(tb[y]) - i128::from(tb[y - 1]));
            let drift =
                (i128::from(ta[x]) - i128::from(ta[i])) - (i128::from(tb[y]) - i128::from(tb[j]));
            if 4 * drift.abs() >= step {
                break;
            }
            n += 1;
        }
        let run = &rows[..n];
        if n >= RUN && (predicts(a, b, run, false) || predicts(a, b, run, true)) {
            let added = map.merge_program(run);
            map.resolved_left.extend(added.into_iter().map(|p| p[0]));
        }
        rows = &rows[n..];
    }
    map.resolved_left.sort_unstable();
}
