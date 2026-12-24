// SPDX-License-Identifier: LGPL-2.1-or-later
//! The feature changes only the primary tracking hash on an existing luma tile.
extern "C" {
    fn framealign_opencv_phash32(tile: *const u8, dst: *mut u8) -> std::os::raw::c_int;
}

pub(crate) fn hash(tile: &[u8; 32 * 32]) -> Result<u64, String> {
    let mut output = [0u8; 8];
    // SAFETY: exactly 1024 readable and eight disjoint writable bytes are
    // borrowed for this call. The shim neither retains them nor unwinds.
    let status = unsafe { framealign_opencv_phash32(tile.as_ptr(), output.as_mut_ptr()) };
    match status {
        0 => Ok(u64::from_le_bytes(output)),
        1 => Err("Unexpected OpenCV pHash result format".into()),
        _ => Err("OpenCV pHash computation failed".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::{prepare_with_hash, Config};
    fn tile(seed: usize) -> [u8; 1024] {
        std::array::from_fn(|i| {
            (i * 37 + i * i / 97 + 13 * seed + (i + seed) % 23 * 73 + seed * i * 11) as u8
        })
    }

    #[test]
    fn bytes_match_opencv_class_api_in_order() {
        // Standalone OpenCV 4.14 PHash::create()->compute on these gray tiles.
        for (seed, expected) in [
            (0, 0x526d00b69d86f573),
            (1, 0x945d0ff68e5e91c8),
            (17, 0xc288fb49eef4b060),
        ] {
            assert_eq!(hash(&tile(seed)).unwrap(), expected);
        }
    }

    #[test]
    fn keep_flat_frames_out_of_tracking_and_replace_raw_texture_hashes() {
        let mut data = vec![0; 1024];
        data.extend(tile(0));
        let cfg = Config {
            refine: true,
            color: false,
            mean64: true,
            texture: true,
            context: false,
            guard_chroma: false,
        };
        let a = prepare_with_hash(&data[..], 2, cfg, false, false, None)
            .unwrap()
            .clip;
        let b = prepare_with_hash(&data[..], 2, cfg, false, false, Some(hash))
            .unwrap()
            .clip;
        assert_eq!(a.grids, b.grids);
        assert_eq!(a.hashes[0], None);
        assert_eq!(b.hashes, vec![None, Some(0x526d00b69d86f573)]);
        assert_eq!(b.raw, vec![hash(&[0; 1024]).unwrap(), 0x526d00b69d86f573]);
    }
}
