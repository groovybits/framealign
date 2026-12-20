//! Compare quiet runs without adding unidentifiable frames to the pair map.
use crate::align::Alignment;
use crate::sadd::{quiet_spans, Color};
use crate::timing::Timing;
use std::fmt::Write;

struct Chunk {
    first: usize,
    end: usize,
    avg: [[f64; 64]; 3],
}

fn chunks(colors: &[Color]) -> Vec<Chunk> {
    quiet_spans(colors)
        .into_iter()
        .map(|[first, end]| {
            let avg = std::array::from_fn(|k| {
                std::array::from_fn(|p| {
                    colors[first..end]
                        .iter()
                        .map(|frame| u32::from(frame[k][p]))
                        .sum::<u32>() as f64
                        / (end - first) as f64
                })
            });
            Chunk { first, end, avg }
        })
        .collect()
}

fn distance(a: &Chunk, b: &Chunk) -> ([f64; 3], f64) {
    let mut error = 0.0;
    let shifts = std::array::from_fn(|k| {
        let changes = a.avg[k].iter().zip(&b.avg[k]).map(|(x, y)| y - x);
        let bias = changes.clone().sum::<f64>() / 64.0;
        error += changes.map(|d| (d - bias).abs()).sum::<f64>() / 64.0 + 0.1 * bias.abs();
        bias
    });
    (shifts, error)
}

fn choices(
    a: &[Chunk],
    b: &[Chunk],
    pairs: &[(usize, usize, u32)],
    reverse: bool,
    search: usize,
) -> Vec<Option<usize>> {
    let entry = |k: usize| {
        let (i, j, _) = pairs[k];
        if reverse {
            (j, i)
        } else {
            (i, j)
        }
    };
    a.iter()
        .map(|x| {
            let before = pairs.partition_point(|p| (if reverse { p.1 } else { p.0 }) < x.first);
            let after = pairs.partition_point(|p| (if reverse { p.1 } else { p.0 }) < x.end);
            let low = if before == 0 {
                0
            } else {
                entry(before - 1).1 + 1
            };
            let high = if after == pairs.len() {
                usize::MAX
            } else {
                entry(after).1
            };
            let mut first = f64::INFINITY;
            let mut second = f64::INFINITY;
            let mut best = None;
            let start = b.partition_point(|y| y.first < x.first.saturating_sub(search));
            for (j, y) in b
                .iter()
                .enumerate()
                .skip(start)
                .take_while(|(_, y)| y.first <= x.first + search)
            {
                if y.end <= low || y.first >= high {
                    continue;
                }
                if before < after && (entry(before).1 < y.first || entry(after - 1).1 >= y.end) {
                    continue;
                }
                let (shift, error) = distance(x, y);
                if shift.iter().any(|v| v.abs() > 16.0) {
                    continue;
                }
                if error < first {
                    second = first;
                    first = error;
                    best = Some(j);
                } else {
                    second = second.min(error);
                }
            }
            if first <= 6.0 && second - first >= 1.0 {
                best
            } else {
                None
            }
        })
        .collect()
}

fn write_ranges(out: &mut String, side: &str, chunks: &[Chunk], clock: Option<&[i64]>) {
    write!(out, "\"{side}\":[").unwrap();
    for (i, x) in chunks.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write!(
            out,
            "{{\"frames\":[{},{}],\"first_last_pts_us\":",
            x.first, x.end
        )
        .unwrap();
        if let Some(pts) = clock {
            write!(out, "[{},{}]", pts[x.first], pts[x.end - 1]).unwrap();
        } else {
            out.push_str("null");
        }
        out.push('}');
    }
    out.push(']');
}

pub fn append(
    out: &mut String,
    colors: [&[Color]; 2],
    clocks: [&Timing; 2],
    map: &Alignment,
    search: usize,
) {
    let [a, b] = colors.map(chunks);
    let left = clocks[0].monotonic_pts(colors[0].len());
    let right = clocks[1].monotonic_pts(colors[1].len());
    out.truncate(out.trim_end().len() - 1);
    out.push_str(",\n  \"static_chunks\":{");
    write_ranges(out, "left", &a, left);
    out.push(',');
    write_ranges(out, "right", &b, right);
    out.push_str(",\"comparisons\":[");
    let mut separator = "";
    if left.is_some() && right.is_some() {
        let x = choices(&a, &b, &map.pairs, false, search);
        let y = choices(&b, &a, &map.pairs, true, search);
        for (i, j) in x.iter().enumerate() {
            let Some(j) = *j else { continue };
            if y[j] != Some(i) {
                continue;
            }
            let (shift, error) = distance(&a[i], &b[j]);
            write!(out,"{separator}{{\"left\":{i},\"right\":{j},\"shift_y_cb_cr\":{shift:?},\"cost\":{error:.4}}}").unwrap();
            separator = ",";
        }
    }
    out.push_str("]}\n}\n");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn holds_can_change_length_and_color() {
        let x = chunks(&[[[80; 64]; 3]; 20]);
        let y = chunks(&[[[86; 64], [88; 64], [76; 64]]; 12]);
        assert_eq!(distance(&x[0], &y[0]).0, [6.0, 8.0, -4.0]);
        assert_eq!(choices(&x, &y, &[], false, 10), [Some(0)]);
        assert_eq!(choices(&y, &x, &[], true, 10), [Some(0)]);
    }

    #[test]
    fn repeated_slates_and_crossing_anchors() {
        let x = chunks(&[[[80; 64]; 3]; 10]);
        let mut samples = [[[80; 64]; 3]; 24];
        samples[10] = [[125; 64]; 3];
        let y = chunks(&samples);
        assert_eq!(choices(&x, &y, &[], false, 30), [None]);
        assert_eq!(choices(&x, &y, &[(10, 10, 0)], false, 30), [Some(0)]);
        assert_eq!(choices(&x, &y, &[(0, 12, 0)], false, 30), [Some(1)]);
    }
}
