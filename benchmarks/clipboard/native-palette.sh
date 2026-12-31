#!/usr/bin/env bash
# Run via the hosted job's dedicated Xvfb session only.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && ${PRIVATE_DISPLAY:-} == github-hosted ]]
: "${DISPLAY:?Missing Xvfb display}"
base=$(mktemp -d)
export HOME="$base/home" XDG_RUNTIME_DIR="$base/runtime" XDG_CONFIG_HOME="$base/config"
mkdir -m 700 "$HOME" "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME" "$base/demo"
printf 'def search_sample():\n    return 42\n' > "$base/demo/example.py"
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
  --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>'
openbox > "$base/wm.log" 2>&1 &
wm=$!
sleep 2
kill -0 "$wm"
target/debug/repowalk-gui "$base/demo" > "$base/gui.log" 2>&1 &
app=$!
cleanup() {
  if [[ $? -ne 0 ]]; then
    tail -n 25 "$base/gui.log"
  fi
  kill "$app" "$wm" 2>/dev/null || true
}
trap cleanup EXIT
window=$(timeout 60 xdotool search --sync --onlyvisible --name '[Rr]epo[Ww]alk' | head -n1)
sleep 5
xdotool windowactivate --sync "$window"
xdotool windowfocus --sync "$window"
[[ $(xdotool getactivewindow) == "$window" ]]
key() {
  if [[ $1 == *+* ]]; then
    xdotool keydown "${1%+*}"
    sleep 0.3
    xdotool key --delay 150 "${1#*+}"
    sleep 0.35
    xdotool keyup "${1%+*}"
  else
    xdotool key --delay 150 "$1"
  fi
  sleep 0.8
}
# The only window captured is our disposable, generated demo.
capture_demo() {
  [[ ${CAPTURE_DEMO:-} == true ]] || return 0
  [[ $(xdotool getwindowpid "$window") == "$app" ]]
  sleep 0.5
  echo "BEGIN-DEMO-$1"
  import -window "$window" -strip -depth 8 png:- | base64 -w 512
  echo "END-DEMO-$1"
}
check_copy() {
  timeout 20 /usr/bin/python3 benchmarks/clipboard/check-accessibility.py "$1"
  key ctrl+a
  key ctrl+c
  local copied
  copied=$(timeout 5 xclip -selection clipboard -out)
  if [[ $copied != "$1" ]]; then
    echo "Unexpected selection after $2, length ${#copied}"
    xdotool getactivewindow getwindowname
    exit 1
  fi
  echo "Verified $2"
}
printf 'initial sentinel' | xclip -selection clipboard -in
key ctrl+k
xdotool type --delay 150 'focusprobe'
sleep 0.5
check_copy 'focusprobe' 'keyboard-only palette focus and native copy'
key Escape
xdotool windowsize --sync "$window" 760 480
sleep 1
printf 'pasted' | xclip -selection clipboard -in
key ctrl+k
key ctrl+v
key End
xdotool type --delay 150 'suffix'
sleep 0.5
capture_demo Palette
check_copy 'pastedsuffix' 'dismissal, narrow-window reopen, native paste and editing'
key Escape
for page in Review Notebook Health Code Explore Overview; do
  key ctrl+k
  xdotool type --delay 100 "go to ${page,,}"
  sleep 0.5
  key Return
  timeout 20 /usr/bin/python3 benchmarks/clipboard/check-accessibility.py "$page" --destination
  echo "Verified keyboard navigation to $page"
  capture_demo "$page"
  if [[ ${CAPTURE_DEMO:-} == true ]]; then
    key ctrl+t
    capture_demo "$page-alt"
    key ctrl+t
    if [[ $page == Code ]]; then
      xdotool mousemove --window "$window" 520 425
      xdotool click --repeat 6 --delay 100 5
      sleep 1
      capture_demo Code-details
    fi
  fi
done
key alt+F4
for _ in {1..30}; do
  if ! kill -0 "$app" 2>/dev/null; then
    wait "$app"
    echo 'Verified clean native close'
    timeout 100 /usr/bin/python3 benchmarks/clipboard/dirty-close.py
    exit 0
  fi
  sleep 0.5
done
echo 'Native window did not close in time'
exit 1
