#!/usr/bin/env bash
# S1 for the real Tauri shell, for a person to run (draft; the entry for docs/need-human-testing.md is in the report of W7).
#
#   tauri-launch.sh <path to the anima-desktop binary> [runs]
#
# The app must already be set up (signed in once, hub address stored) because the script cannot do that. It starts the
# app on a virtual X display (Xvfb), records that display at 60 frames/s with ffmpeg, and reports, for each run:
#   first_pixels_ms  the first frame that differs from the empty display (the window was drawn)
#   settled_ms       the last frame that differs from the final frame (nothing changes after it)
# Both are measured from the moment the app is spawned. ffmpeg starts first and its clock starts at its first frame, so the
# spawn offset is taken with `date` after ffmpeg was started: the error is the start-up of ffmpeg (estimate: 50 to 150 ms). They are NOT "first device row painted": a person who records the same
# run (for example with ffmpeg to a file) must look at it to see which frame shows the first device row. Needs: Xvfb, ffmpeg, bash.
set -euo pipefail
binary=${1:?path to the anima-desktop binary}
runs=${2:-5}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export WEBKIT_DISABLE_DMABUF_RENDERER=1 LIBGL_ALWAYS_SOFTWARE=1

for run in $(seq 1 "$runs"); do
  display=:$((90 + run))
  Xvfb "$display" -screen 0 1280x800x24 -nolisten tcp &
  xvfb=$!
  sleep 0.5
  ffmpeg -loglevel error -f x11grab -framerate 60 -video_size 1280x800 -i "$display" -t 12 -f framemd5 "$work/$run.md5" &
  recorder=$!
  recording_ns=$(date +%s%N)
  sleep 0.3
  spawn_ns=$(date +%s%N)
  DISPLAY=$display taskset -c 0-3,12-15 "$binary" >"$work/$run.log" 2>&1 &
  app=$!
  wait "$recorder" || true
  kill "$app" "$xvfb" 2>/dev/null || true
  wait 2>/dev/null || true
  # framemd5 lines: stream, dts, pts, duration, size, md5. The first frame is the empty display; the app is spawned after about 0.3 s of recording.
  awk -F', *' -v run="$run" -v offset="$(((spawn_ns - recording_ns) / 1000000))" '
    /^#/ || NF < 6 { next }
    { n++; hash[n] = $6; at[n] = $3 }
    END {
      first = 0; settled = 0
      for (i = 2; i <= n; i++) if (hash[i] != hash[1] && first == 0) first = at[i]
      for (i = 1; i < n; i++) if (hash[i] != hash[n]) settled = at[i + 1]
      printf "run %d: first_pixels_ms=%d settled_ms=%d (from the spawn of the app)\n", run, first / 90 - offset, settled / 90 - offset
    }' "$work/$run.md5"
done
