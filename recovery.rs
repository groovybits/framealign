//! Far-away search hints. A hint moves the center of a normal search.
//! It never grants a match, overrides the repeat veto or bypasses review.
use crate::refine::Clip;
use std::collections::HashMap;

const BAND_BITS: u32 = 16;
const BANDS: u32 = 4;
const MAX_BUCKET: usize = 32;
const RUN: usize = 4;

fn keys(hash: u64) -> impl Iterator<Item = u32> {
    (0..BANDS).map(move |band| (band << BAND_BITS) | ((hash >> (band * BAND_BITS)) as u16 as u32))
}

pub(crate) fn centers(a: &Clip, b: &Clip) -> Vec<Option<usize>> {
    let mut buckets: HashMap<u32, Vec<usize>> = HashMap::new();
    for (j, h) in b.hashes.iter().enumerate() {
        let Some(h) = h else { continue };
        for key in keys(*h) {
            let slot = buckets.entry(key).or_default();
            // Cap work on recurring graphics. A saturated bucket cannot steer us.
            if slot.len() <= MAX_BUCKET {
                slot.push(j);
            }
        }
    }
    let mut candidate = vec![None; a.hashes.len()];
    for (i, h) in a.hashes.iter().enumerate() {
        let Some(h) = h else { continue };
        let mut unique = None;
        let mut ambiguous = false;
        'bands: for key in keys(*h) {
            let Some(bucket) = buckets.get(&key) else {
                continue;
            };
            if bucket.len() > MAX_BUCKET {
                continue;
            }
            for &j in bucket {
                if unique == Some(j) || (b.hashes[j].unwrap() ^ h).count_ones() > 3 {
                    continue;
                }
                let cost: u32 = a.grids[i]
                    .iter()
                    .zip(&b.grids[j])
                    .map(|(x, y)| u32::from(x.abs_diff(*y)))
                    .sum();
                if cost > 3 * 1024 {
                    continue;
                }
                if unique.is_some() {
                    ambiguous = true;
                    break 'bands;
                }
                unique = Some(j);
            }
        }
        if !ambiguous {
            candidate[i] = unique;
        }
    }
    let mut confirmed = vec![None; candidate.len()];
    for (start, run) in candidate.windows(RUN).enumerate() {
        let Some(j) = run[0] else { continue };
        if run.iter().enumerate().all(|(n, p)| *p == Some(j + n)) {
            confirmed[start..start + RUN].copy_from_slice(run);
        }
    }
    confirmed
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clip(ids: &[usize]) -> Clip {
        Clip {
            traces: Vec::new(),
            raw: Vec::new(),
            hashes: ids
                .iter()
                .map(|&i| Some((i as u64).wrapping_mul(0x9e3779b97f4a7c15)))
                .collect(),
            grids: ids.iter().map(|&i| [i as u16; 256]).collect(),
        }
    }
    #[test]
    fn short_or_repeated_runs_cannot_move_the_window() {
        let a = clip(&[1, 2, 3, 4]);
        assert_eq!(centers(&a, &clip(&[5, 1, 2, 3, 6])), vec![None; 4]);
        assert_eq!(centers(&a, &clip(&[1, 2, 3, 4, 1, 2, 3, 4])), vec![None; 4]);
        assert_eq!(
            centers(&a, &clip(&[9, 1, 2, 3, 4])),
            vec![Some(1), Some(2), Some(3), Some(4)]
        );
    }
}
