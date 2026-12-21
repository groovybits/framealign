// SPDX-License-Identifier: LGPL-2.1-or-later
//! Standalone probe for six packed Y, Cb, Cr frames per observation.
//! Each lane supplies the previous, current and following image, in that order.
mod neighborhood;
use std::io::{self, Read};
fn main() -> io::Result<()> {
    let (w, h) = match std::env::args().nth(1).as_deref() {
        Some("32") => (32, 32),
        Some("128") => (128, 72),
        _ => panic!("expected 32 or 128 as grid width"),
    };
    let s = w * h * 3;
    let mut buf = vec![0; 6 * s];
    let mut inp = io::stdin().lock();
    while inp.read(&mut buf[..1])? != 0 {
        inp.read_exact(&mut buf[1..])?;
        let triple =
            |start: usize| std::array::from_fn(|t| &buf[(start + t) * s..(start + t + 1) * s]);
        let v = neighborhood::measure(triple(0), triple(3), w, h);
        println!(
            "{} {} {} {} {} {} {} {}",
            v.peak, v.noise, v.center, v.neighborhood, v.whole, v.phase, v.sad, v.surrounding
        );
    }
    Ok(())
}
