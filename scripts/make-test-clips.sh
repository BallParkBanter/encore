#!/usr/bin/env bash
# Made-up test clips for Encore's checks (encore #1). ffmpeg test patterns and tones only:
# nothing from Bo's real videos or photos, ever.
#   scripts/make-test-clips.sh [DIR]     (default ~/build/encore-media)
# 1. Lake test 1080p H264.mp4        H.264 High 1920x1080 30 fps, 8 Mbit/s, AAC stereo, 2 min,
#    with "Lake test 1080p H264.en.srt" next to it (a matching subtitle file)
# 2. Coast test 1080p HEVC 10-bit.mov HEVC Main 10 1920x1080 30 fps, HLG colours like an iPhone,
#    with TWO audio tracks: the first (default) one tagged with an unknown codec ("apac", like
#    Apple's spatial audio, which no Linux decoder plays), the second plain AAC; 1 min
# 3. Aurora test 4K.mp4               H.264 3840x2160 30 fps, 10 s (too heavy for the phone)
# 4. Dunes test subtitles.mkv         H.264 1280x720, AAC, English + Spanish subtitles inside, 40 s,
#    and "Dunes test subtitles.en.srt" next to it
set -euo pipefail
D=${1:-$HOME/build/encore-media}
mkdir -p "$D"; cd "$D"
F="ffmpeg -hide_banner -loglevel error -y"
AUD="sine=frequency=440:sample_rate=48000"
$F -f lavfi -i "testsrc2=size=1920x1080:rate=30" -f lavfi -i "$AUD" -t 120 -c:v libx264 -profile:v high -pix_fmt yuv420p \
  -preset fast -b:v 8M -maxrate 10M -bufsize 16M -g 60 -c:a aac -b:a 128k -ac 2 -movflags +faststart "Lake test 1080p H264.mp4"
python3 - "Lake test 1080p H264.en.srt" <<'PY'
import sys
with open(sys.argv[1], "w") as f:
    for i in range(40):
        a, b = i * 3, i * 3 + 2
        f.write(f"{i+1}\n00:{a//60:02d}:{a%60:02d},000 --> 00:{b//60:02d}:{b%60:02d},500\nMade-up line {i+1} from the .srt next to the video\n\n")
PY
# HEVC 10-bit: the first audio track gets the fourcc "apac" (unknown to FFmpeg), the second is AAC.
$F -f lavfi -i "testsrc2=size=1920x1080:rate=30" -f lavfi -i "$AUD" -f lavfi -i "sine=frequency=660:sample_rate=48000" -t 60 \
  -map 0:v -map 1:a -map 2:a -c:v libx265 -tag:v hvc1 -pix_fmt yuv420p10le -preset ultrafast -b:v 10M \
  -color_primaries bt2020 -color_trc arib-std-b67 -colorspace bt2020nc \
  -x265-params log-level=error:colorprim=bt2020:transfer=arib-std-b67:colormatrix=bt2020nc \
  -c:a aac -b:a 128k -ac 2 -disposition:a:0 default -disposition:a:1 0 \
  -metadata:s:a:0 language=eng -metadata:s:a:1 language=eng -movflags +write_colr+faststart "Coast test 1080p HEVC 10-bit.mov"
# ffmpeg will not write an unknown tag, so rename the first audio sample entry afterwards
# (the same trick as Backroom's make.sh uses for the HLG colr box).
python3 - "Coast test 1080p HEVC 10-bit.mov" <<'PY2'
import sys
p = sys.argv[1]
d = bytearray(open(p, "rb").read())
i = d.find(b"mp4a")
assert i > 0, "no mp4a sample entry"
d[i:i + 4] = b"apac"
# ...and hide its decoder setup (esds), so FFmpeg cannot guess AAC from it either.
j = d.find(b"esds", i)
assert j > 0, "no esds"
d[j:j + 4] = b"free"
open(p, "wb").write(d)
print("first audio track renamed to apac at byte", i)
PY2
$F -f lavfi -i "testsrc2=size=3840x2160:rate=30" -f lavfi -i "$AUD" -t 10 -c:v libx264 -pix_fmt yuv420p -preset ultrafast \
  -b:v 20M -c:a aac -ac 2 -movflags +faststart "Aurora test 4K.mp4"
python3 - <<'PY'
for lang, word in (("en", "English"), ("es", "Spanish")):
    with open(f"/tmp/encore-sub-{lang}.srt", "w") as f:
        for i in range(14):
            a, b = i * 3, i * 3 + 2
            f.write(f"{i+1}\n00:00:{a:02d},000 --> 00:00:{b:02d},500\n{word} line {i+1} inside the file\n\n")
PY
$F -f lavfi -i "testsrc2=size=1280x720:rate=30" -f lavfi -i "$AUD" -i /tmp/encore-sub-en.srt -i /tmp/encore-sub-es.srt -t 40 \
  -map 0:v -map 1:a -map 2 -map 3 -c:v libx264 -pix_fmt yuv420p -preset fast -b:v 3M -c:a aac -ac 2 -c:s srt \
  -metadata:s:s:0 language=eng -metadata:s:s:1 language=spa "Dunes test subtitles.mkv"
# A matching subtitle file next to the subtitles clip too (the mockup's subtitles phone).
cp "Lake test 1080p H264.en.srt" "Dunes test subtitles.en.srt"
ls -la "$D"
