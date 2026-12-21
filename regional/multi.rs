// SPDX-License-Identifier: LGPL-2.1-or-later
//! Test for consistent local timing residuals on separate motion tracks.
const GRID: usize = 4;
const CELLS: usize = GRID * GRID;
#[derive(Default, Clone, Copy)]
struct Acc {
    weight: i64,
    x: i64,
    y: i64,
    n: [i64; 3],
    dot: [i64; 3],
    power: [i64; 3],
    error: [i64; 3],
    donor: [[i64; 3]; 2],
    de: [[i64; 3]; 2],
}
#[derive(Clone, Copy, Default)]
struct Tile {
    x: i32,
    y: i32,
    n: [i32; 3],
    rate: [i32; 3],
    noise: [i32; 3],
    donor: [[i32; 3]; 2],
}
// Each 4:2:0 sample covers a 2 by 2 luma block.
fn sample(pic: &[u8], w: usize, k: usize) -> [i64; 3] {
    let a = (k + k / w * w) * 2;
    let area = pic.len() / 6;
    let get = |i: usize| i64::from(pic[i]);
    [
        (get(a) + get(a + 1) + get(a + 2 * w) + get(a + 2 * w + 1) + 2) / 4,
        get(4 * area + k),
        get(5 * area + k),
    ]
}
// Regress the picture difference against motion, separately for Y, U
// and V. Compare with both one-sided donors to disambiguate the sign.
// Projections are basis points, noise is mean square sample error.
fn measure(frames: [&[u8]; 4], size: (usize, usize)) -> [Tile; CELLS] {
    let (w, h) = (size.0 / 2, size.1 / 2);
    let mut sums = [Acc::default(); CELLS];
    // Maintain approximately the same minimum fractional area at HD.
    let area = (w * h).max(128 * 72) as i64;
    for y in 0..h {
        for x in 0..w {
            let k = y * w + x;
            let [prev, center, next, other] = frames.map(|pic| sample(pic, w, k));
            let cell = &mut sums[(y * GRID / h) * GRID + x * GRID / w];
            let mut mass = 0;
            for c in 0..3 {
                let delta = next[c] - prev[c];
                if delta.abs() < 40 {
                    continue;
                }
                let error = other[c] - center[c];
                mass += delta.abs();
                cell.power[c] += delta * delta;
                cell.dot[c] += delta * error;
                cell.error[c] += error * error;
                cell.n[c] += 1;
                for (index, base) in [prev, next].into_iter().enumerate() {
                    let diff = base[c] - center[c];
                    if diff.abs() < 40 {
                        continue;
                    }
                    cell.donor[index][c] += diff * error;
                    cell.de[index][c] += diff * diff;
                }
            }
            cell.weight += mass;
            cell.x += x as i64 * mass;
            cell.y += y as i64 * mass;
        }
    }
    sums.map(|a| {
        if a.weight == 0 {
            return Tile::default();
        }
        let project = |dot: i64, e: i64| (10000 * dot / e.max(1)).clamp(-5000, 5000) as i32;
        Tile {
            x: (a.x * 1024 / a.weight / w as i64) as i32,
            y: (a.y * 1024 / a.weight / h as i64) as i32,
            n: a.n.map(|v| (v * 128 * 72 / area) as i32),
            rate: std::array::from_fn(|k| project(a.dot[k], a.power[k])),
            noise: std::array::from_fn(|k| (a.error[k] / a.n[k].max(1)) as i32),
            donor: std::array::from_fn(|r| {
                std::array::from_fn(|k| project(a.donor[r][k], a.de[r][k]))
            }),
        }
    })
}
type Map = [Tile; CELLS];
impl Tile {
    fn active(self, c: usize) -> bool {
        let y = self.n[0] >= 36 && self.noise[0] <= 900;
        let uv = (1..=2).all(|k| self.n[k] >= 12 && self.noise[k] <= 900);
        match c {
            0 => y,
            1 => uv,
            _ => y && uv,
        }
    }
    fn strength(self, c: usize, d: usize) -> i32 {
        let sign = 2 * d as i32 - 1;
        let p = self.rate.map(|x| x * sign);
        let uv = (p[1] + p[2]) / 2;
        match c {
            0 => p[0],
            1 => uv,
            _ => (p[0] + uv) / 2,
        }
        .clamp(-1000, 1000)
    }
    fn center(self, c: usize, d: usize) -> bool {
        let sign = 2 * d as i32 - 1;
        let p = self.rate.map(|x| x * sign);
        let q = self.donor[d];
        let a = self.donor[1 - d];
        let uv = (p[1] + p[2]) / 2;
        let yc = self.noise[0];
        let cc = (self.noise[1] + self.noise[2]) / 2;
        match c {
            0 => p[0] >= 260 && q[0] >= 360 && q[0] > a[0] && yc < 240,
            1 => uv >= 360 && p[1].min(p[2]) >= 125 && q[1] + q[2] > a[1] + a[2] && cc < 550,
            _ => {
                uv >= 150
                    && p[0] >= 125
                    && yc < 160
                    && cc < 256
                    && q[0] > a[0]
                    && q[1] + q[2] > a[1] + a[2]
            }
        }
    }
    fn distance(self, next: Self) -> i32 {
        (self.x - next.x).pow(2) + (self.y - next.y).pow(2)
    }
}
// Reciprocal nearest motion centroids prevent tracks from sharing a tile.
fn follow(t: Tile, cells: &Map, c: usize) -> Option<usize> {
    (0..CELLS)
        .filter(|&k| cells[k].active(c))
        .min_by_key(|&k| t.distance(cells[k]))
        .filter(|&k| t.distance(cells[k]) <= 224 * 224)
}
fn track(rows: &[&Map; 7], start: usize, c: usize, d: usize) -> bool {
    let (mut votes, mut sum) = (1, rows[3][start].strength(c, d));
    for sign in [-1, 1] {
        let mut k = start;
        let mut slot = 3;
        let mut good = 0;
        for _ in 0..3 {
            let step = (slot as i32 + sign) as usize;
            let Some(next) = follow(rows[slot][k], rows[step], c) else {
                break;
            };
            if follow(rows[step][next], rows[slot], c) != Some(k) {
                break;
            }
            let v = rows[step][next].strength(c, d);
            sum += v;
            if v >= [180, 200, 90][c] {
                good += 1;
            }
            k = next;
            slot = step;
        }
        if good == 0 {
            return false;
        }
        votes += good;
    }
    votes >= 5 && sum >= 7 * [205, 235, 120][c]
}
// Test luma, paired chroma, then combined evidence in either direction.
// Cap scene activity and noise to reduce votes from codec artifacts.
fn screen(rows: &[&Map; 7]) -> u8 {
    let mut mask = 0;
    for c in 0..3 {
        for d in 0..2 {
            let mut active = 0;
            let mut score = 0;
            let mut candidates = Vec::new();
            for (k, t) in rows[3].iter().enumerate() {
                if !t.active(c) {
                    continue;
                }
                active += 1;
                score += t.strength(c, d);
                if t.center(c, d) {
                    candidates.push(k);
                }
            }
            if active < 3
                || active > [12, 10, 10][c]
                || candidates.len() < 3
                || score < active * [100, 210, 160][c]
            {
                continue;
            }
            let y: i64 = rows[3]
                .iter()
                .map(|t| t.n[0] as i64 * t.noise[0] as i64)
                .sum();
            let count: i64 = rows[3].iter().map(|t| t.n[0] as i64).sum();
            if y > count * [169, 144, 81][c] {
                continue;
            }
            if c == 0
                && y > count * 81
                && candidates.iter().filter(|&&k| rows[3][k].active(1)).count() < 3
            {
                continue;
            }
            if c == 1 && rows[3].iter().filter(|t| t.active(0)).count() > 12 {
                continue;
            }
            candidates.retain(|&k| track(rows, k, c, d));
            if candidates.len() < 3 {
                continue;
            }
            for (pos, &i) in candidates.iter().enumerate() {
                if candidates[..pos]
                    .iter()
                    .any(|&j| rows[3][i].distance(rows[3][j]) >= 240 * 240)
                {
                    mask |= 1 << (2 * c + d);
                    break;
                }
            }
        }
    }
    mask
}

// Center the clocks on this lock. A delivery can drop up to two frames
// between pictures. Never interpolate a donor from the slower clock.
fn window(source: &[i64], delivered: &[i64], p: usize, q: usize) -> Option<[usize; 7]> {
    if q < 3 || q + 3 >= delivered.len() {
        return None;
    }
    let shift = i128::from(source[p]) - i128::from(delivered[q]);
    let mut map = [0usize; 7];
    for (t, i) in delivered[q - 3..=q + 3].iter().zip(&mut map) {
        let goal = shift + i128::from(*t);
        *i = source.partition_point(|&s| i128::from(s) < goal - 2_000);
        if *i == 0 || *i + 1 >= source.len() || i128::from(source[*i]) > goal + 2_000 {
            return None;
        }
    }
    if map[3] != p || map.windows(2).any(|x| !(1..=3).contains(&(x[1] - x[0]))) {
        return None;
    }
    let mut shortest = i128::MAX;
    let mut longest = 0;
    for t in source[map[0] - 1..=map[6] + 1].windows(2) {
        let delta = i128::from(t[1]) - i128::from(t[0]);
        shortest = shortest.min(delta);
        longest = longest.max(delta);
    }
    (shortest >= 8_000 && longest - shortest <= 2_000).then_some(map)
}

// Require independently matched anchors on both sides. Reject a conflicting
// lock in either half of the window, including across an edit boundary.
fn anchored(locks: &[(usize, usize)], a: usize, q: usize, map: [usize; 7]) -> bool {
    let coord = |(i, j)| if a == 0 { (i, j) } else { (j, i) };
    let start = locks.partition_point(|&pair| {
        let (x, y) = coord(pair);
        x < map[0] && y < q - 3
    });
    let mut left = false;
    let mut right = false;
    for &pair in &locks[start..] {
        let (x, y) = coord(pair);
        if x > map[6] && y > q + 3 {
            break;
        }
        if !(q - 3..=q + 3).contains(&y) || map[y + 3 - q] != x {
            return false;
        }
        left |= y < q;
        right |= y > q;
    }
    left && right
}

// Even a clean center can show coherent prediction errors on several tracks.
// Require the same plane test, donor direction and source deck to agree at
// a majority of the seven pictures, with locks on both sides. Never use a replacement
// or an inferred pair as a supporting center. Bits are independent hypotheses.
fn sustained(
    hits: &std::collections::BTreeMap<(usize, usize), u8>,
    map: [usize; 7],
    q: usize,
) -> bool {
    let center = hits[&(map[3], q)];
    // A bit in both masks appears at least twice in that half-window.
    let support = |indices: std::ops::Range<usize>| {
        let mut seen = 0;
        let mut repeated = 0;
        for r in indices {
            if let Some(&bits) = hits.get(&(map[r], q - 3 + r)) {
                repeated |= seen & bits;
                seen |= bits;
            }
        }
        (seen, repeated)
    };
    let (left, two_left) = support(0..3);
    let (right, two_right) = support(4..7);
    center & left & right & (two_left | two_right) != 0
}

// Dimensions, sorted clocks, one-to-one locks and buffer sizes were
// validated by the caller. Cache by actual source and delivery indices.
pub(super) fn evaluate(
    raw: [&[u8]; 2],
    times: [&[i64]; 2],
    size: (usize, usize),
    fixed: &[(usize, usize)],
) -> Vec<(usize, usize)> {
    use std::collections::BTreeMap;
    let stride = size.0 * size.1 * 3 / 2;
    let frame = |k: usize, t: usize| &raw[k][stride * t..stride * (t + 1)];
    let locks = fixed;
    let mut cache = BTreeMap::new();
    let mut hits = [BTreeMap::new(), BTreeMap::new()];
    let mut suspects = Vec::new();
    for &(i, j) in locks {
        for (a, p, q) in [(0, i, j), (1, j, i)] {
            let Some(indices) = window(times[a], times[1 - a], p, q) else {
                continue;
            };
            if !anchored(locks, a, q, indices) {
                continue;
            }
            let mut rows = [[Tile::default(); CELLS]; 7];
            for (r, x) in indices.into_iter().enumerate() {
                let y = q - 3 + r;
                rows[r] = *cache.entry((a, x, y)).or_insert_with(|| {
                    measure(
                        [
                            frame(a, x - 1),
                            frame(a, x),
                            frame(a, x + 1),
                            frame(1 - a, y),
                        ],
                        size,
                    )
                });
            }
            let mask = screen(&std::array::from_fn::<_, 7, _>(|k| &rows[k]));
            if mask != 0 {
                hits[a].insert((p, q), mask);
                suspects.push(((i, j), a, indices, q));
            }
        }
    }
    let mut rejected = Vec::new();
    for (pair, a, indices, q) in suspects {
        if rejected.last() != Some(&pair) && sustained(&hits[a], indices, q) {
            rejected.push(pair);
        }
    }
    rejected
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follow_source_ticks_despite_skips_and_different_origins() {
        let map = [2, 3, 5, 6, 8, 9, 11];
        let a: Vec<_> = (0..14).map(|i| i64::MIN + 1 + i * 33_333).collect();
        let mut b = map.map(|k| i64::MAX - (12 - k as i64) * 33_333);
        assert_eq!(window(&a, &b, 6, 3), Some(map));
        assert!(window(&b, &a, 3, 6).is_none());
        assert!(window(&a, &b, 5, 2).is_none());
        b[2] += 1_000;
        assert_eq!(window(&a, &b, 6, 3), Some(map));
        b[2] += 2_000;
        assert!(window(&a, &b, 6, 3).is_none());
        assert!(anchored(&[(3, 1), (6, 3), (9, 5)], 0, 3, map));
        assert!(anchored(&[(1, 3), (3, 6), (5, 9)], 1, 3, map));
        assert!(!anchored(&[(3, 1), (6, 3)], 0, 3, map));
        assert!(!anchored(&[(3, 1), (6, 3), (7, 4), (9, 5)], 0, 3, map));
    }

    #[test]
    fn require_distinct_tracks_and_clean_center_protection() {
        let mut frames = [[Tile::default(); CELLS]; 7];
        for (i, frame) in frames.iter_mut().enumerate() {
            for (k, tile) in frame.iter_mut().take(3).enumerate() {
                tile.x = 100 + 300 * k as i32 + i as i32 * 4;
                tile.n[0] = 60;
                tile.rate[0] = 410;
                tile.donor[1][0] = 550;
            }
        }
        let decide = |maps: &[Map; 7]| screen(&std::array::from_fn::<_, 7, _>(|k| &maps[k])) != 0;
        assert!(decide(&frames));
        let mut clean = frames;
        clean[3][0].rate[0] = 0;
        assert!(!decide(&clean));
        let mut coalesced = frames;
        for row in &mut coalesced[4..] {
            row[1] = Tile::default();
        }
        assert!(!decide(&coalesced));
        frames[0..3].fill([Tile::default(); CELLS]);
        assert!(!decide(&frames));
    }

    #[test]
    fn require_separate_locks_with_the_same_hypothesis() {
        use std::collections::BTreeMap;
        let map = [2, 3, 5, 6, 8, 9, 11];
        let mut hits = BTreeMap::from([((6, 3), 3)]);
        assert!(!sustained(&hits, map, 3));
        hits.insert((8, 4), 1);
        hits.insert((9, 5), 2);
        assert!(!sustained(&hits, map, 3));
        hits.insert((4, 1), 1);
        assert!(!sustained(&hits, map, 3));
        hits.insert((3, 1), 5);
        assert!(!sustained(&hits, map, 3));
        hits.insert((11, 6), 1);
        assert!(sustained(&hits, map, 3));
        hits.remove(&(3, 1));
        assert!(!sustained(&hits, map, 3));
        hits.insert((2, 0), 2);
        hits.insert((5, 2), 6);
        assert!(sustained(&hits, map, 3));
    }
}
