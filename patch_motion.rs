//! Offline three-picture evidence. No timing, edit labels or matcher state as inputs.
//! One record is a left triplet, then a right triplet. Frames are planar Y, U, V.
use std::io::{self, Read, Write};

#[derive(Default, Clone, Copy)]
struct Evidence {
    change: [i64; 2],
    agree: [i64; 2],
    phase: [i64; 2],
    coupling: i64,
    residual: i64,
}

impl Evidence {
    fn accumulate(&mut self, x: [i64; 3], y: [i64; 3]) {
        let r = y[1] - x[1];
        self.residual += r * r;
        let mut steps = [0; 2];
        for (d, k) in [0, 2].into_iter().enumerate() {
            let a = x[k] - x[1];
            let b = y[k] - y[1];
            steps[d] = a + b;
            self.change[d] += steps[d] * steps[d];
            self.agree[d] += 4 * a * b - a * a - b * b;
            self.phase[d] += r * steps[d];
        }
        self.coupling += steps[0] * steps[1];
    }

    fn weak(self) -> i64 {
        self.change[0].min(self.change[1])
    }

    fn assess(self, noise: i64) -> [i64; 6] {
        let [a, b] = self.change;
        let [l, r] = self.phase;
        let c = self.coupling;
        // The absolute motion phase is twice the projection onto each summed step.
        let aligned = self.weak() > 0 && self.agree.iter().all(|&v| v >= 0);
        let visible =
            aligned && self.weak() >= 64 * noise && 64 * (self.residual - noise) <= self.weak();
        let pass = |n: i64| visible && 2 * n * l.abs() <= a && 2 * n * r.abs() <= b;
        // v = (next - previous)/4, q = (next + previous)/4 from summed steps.
        // Remove the component parallel to q before measuring the phase along v.
        // Decline when less than 1/4 of v's energy survives the projection.
        let vv = i128::from(a + b - 2 * c);
        let qq = i128::from(a + b + 2 * c);
        let vq = i128::from(b - a);
        let det = vv * qq - vq * vq;
        let (num, den) = if qq == 0 {
            (4 * i128::from(r - l), vv)
        } else {
            (4 * (i128::from(r - l) * qq - i128::from(r + l) * vq), det)
        };
        let tangent = visible && den > 0 && 4 * det >= vv * qq && 80 * num.abs() <= den;
        let loose = pass(40);
        [aligned, visible, loose, pass(80), tangent, loose && tangent].map(i64::from)
    }
}

fn main() -> io::Result<()> {
    let (w, h) = match std::env::args().nth(1).as_deref() {
        Some("32") => (32, 32),
        Some("128") => (128, 72),
        _ => panic!("Choose 32 or 128"),
    };
    let n = w * h * 3;
    let count = w * h / 64;
    let mut data = vec![0u8; 6 * n];
    let mut input = io::stdin().lock();
    let mut out = io::BufWriter::new(io::stdout().lock());
    while input.read(&mut data[..1])? > 0 {
        input.read_exact(&mut data[1..])?;
        let mut parts = vec![Evidence::default(); count];
        let mut frame = Evidence::default();
        for i in 0..n {
            let k = (i % (w * h) / w / 8) * (w / 8) + i % w / 8;
            let read = |j| std::array::from_fn(|t| i64::from(data[(j + t) * n + i]));
            let (x, y) = (read(0usize), read(3usize));
            parts[k].accumulate(x, y);
            frame.accumulate(x, y);
        }
        let mut by_change: Vec<_> = (0..count).collect();
        by_change.sort_by_key(|&k| (parts[k].weak(), k));
        let best = *by_change.last().unwrap();
        let mut floor: Vec<_> = by_change[..count / 2]
            .iter()
            .map(|&k| parts[k].residual)
            .collect();
        floor.sort_unstable();
        let noise = floor[count / 4].max(192);
        write!(out, "{best} {noise}")?;
        for (v, m) in [(frame, count as i64), (parts[best], 1)] {
            for x in v.assess(m * noise) {
                write!(out, " {x}")?;
            }
        }
        writeln!(out)?;
    }
    out.flush()
}
