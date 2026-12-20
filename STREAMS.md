# FrameAlign streaming checks

Christi Kennedy

## Check the local inputs

The suite builds four seconds of video, two H.264 variants, a separate one-second insert and test manifests in a private temporary directory. It needs Python 3.10+, a POSIX filesystem with symlinks, and FFmpeg with libx264, testsrc2 and HLS support. Keep the two Python scripts together.

```sh
cargo build --locked --offline --release
python3 adaptive.py target/release/framealign --strict --http
```

The checks compare the exact frame pairs, gaps, timestamps and selected video dimensions. On the Mac build with FFmpeg 9.0.1 and no DASH demuxer, 33 checks passed with alpha.8. DASH was skipped. The two optional `--http` checks recovered all 96 shared frames on both MPEG-TS and fragmented MP4 over loopback. These checks cover local HTTP playback. Sustained live streaming remains untested.

The two variants are selected independently. No test forces an adaptive bitrate player to switch variants midstream. The open-playlist deadline test uses a local playlist without an end marker. No segments arrive while it waits.

## Align a local VOD with an insert

Use short trusted media playlists, their local segments, and compatible codecs, time bases and dimensions across the periods. A master playlist must be resolved to one media playlist first.

```sh
python3 hls_periods.py target/release/framealign reference.mp4 candidate.m3u8 --temporal --sadd -o pairs.json
```

The helper reopens each period as an independent playlist and passes a temporary concat input to FFmpeg. It reads the original files without changing them. It uses the declared durations to join the timeline. Reported timestamps belong to the joined comparison and can differ from source timestamps. The helper supports simple relative segment names, MPEG-TS or fragmented MP4, closed playlists and unencrypted local media. It rejects missing or empty files, gap markers, byte ranges, encryption tags and open playlists. It cannot verify that every referenced frame is decodable or that the declared durations are correct.

In both packaging formats the 24-frame insertion at frame 48 left candidate frames 48 through 71 unmatched. All 96 shared frames matched. Reversing the inputs reversed the gap. Replacing the same second left frames 48 through 71 unmatched on both sides and all 72 remaining pairs matched. A real gap does not establish that it contains an ad.
