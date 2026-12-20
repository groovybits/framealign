# Comparing the two perceptual hashes

Christi Kennedy

The optional Rust module in `mean64.rs` computes the FFmpeg phash fingerprint from a grayscale thumbnail. The 63-bit median and 64-bit mean methods have different thresholds and bit layouts. Compare fingerprints only within the same method.

## Run the checks

Run from the directory containing `mean64.rs`, the existing FrameAlign `hash.rs`, and `hash_audit.py`. In a Cargo checkout, run the same commands from the project root with `src/mean64.rs` and `tests/hash_audit.py` instead. Use Rust 2021, Python 3.10 or newer, a full FFmpeg on PATH and an FFmpeg build with the phash filter. The demo folder must contain the generated FrameAlign edit test files `reference.mkv` and `edited.mp4`.

```sh
rustc --edition 2021 --test mean64.rs -o mean64-tests
./mean64-tests
python3 hash_audit.py /path/to/ffmpeg-phalign /path/to/demo
```

The Python test builds a temporary Rust reader. It finds the two modules beside the script or in the adjacent source tree. Set `--src /path/to/src` for another layout. The optional `--footage` argument accepts one or more folders made by `footage.make` with 192 reference frames and edited 181-frame encodes. Each folder needs the reference and the original unmodified test recipes. The script relies on the edit list to identify the expected partner. Input filenames and picture data stay local.

## Observations

On the Mac test, `Mean64::raw` agreed with FFmpeg phash on all 1,522 control and demo thumbnails, including 256 constant gray levels, two ramps, 1,024 seeded random arrays and 240 demo pictures. Including three short excerpts at 16 compression settings each brought the total to 10,786 identical hashes. The optional `Mean64::hash` applies a separate minimum contrast check for alignment. It returns no matchable hash for a flat picture.

| Test | Eligible pairs | Median63 unique best | Mean64 unique best |
| --- | ---: | ---: | ---: |
| Generated edit | 119 | 105 | 108 |
| H.264 | 3,258 | 231 | 281 |
| HEVC | 2,172 | 166 | 179 |
| VP9 | 1,629 | 160 | 183 |
| AV1 | 1,629 | 154 | 164 |
| All 48 downscales | 8,688 | 711 | 807 |

For each known pair, the script compares its Hamming distance against up to four candidates on either side of the correct frame. A tie does not count as a unique best. The search uses the known answer as its center. These counts measure local discrimination only. They do not measure the matcher's accuracy or how many pairs it recovers.

Of the 8,688 edited pairs, 8,681 satisfied a distance limit of eight bits with median63 and all 8,688 did with mean64. Many adjacent pictures pass the same limit, so hash distance alone cannot reliably identify a partner.

## Sampling and bit layout

The compatibility check sends the same 32 by 32 grayscale bytes to both implementations. FrameAlign normally uses FFmpeg area scaling and gray conversion. Native phash directly samples luma, or converts supported RGB formats, and applies its own area weights and rounding. On the original demo files, 218 of 240 native frame hashes equaled the scaled-gray mean64 hashes. Equal hash code does not ensure identical full-frame results when preprocessing differs.

Mean64 stores the first DCT row in the most significant byte. Each row sets its low bit for horizontal frequency zero. The DC coefficient is set to zero before computing the mean and still participates in the comparison. Median63 omits DC, thresholds the 63 remaining coefficients at their median and packs the frequencies from the least significant bit.
