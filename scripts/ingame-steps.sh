# The steps of freecam's in-game run, for amml's runner (docs/ingame.md in amml). The run plays in the world
# amml-test-freecam (cheats are on). Held keys (W) reach the game as real key events, so the bind matcher sees them
# under the lease. Posted mouse messages never reach the game in the background, so no row needs the mouse.
# The logs are `loader`, `modmanager` and `freecam`.

# the number of `freecam off` lines before the first flight stop and after it
off_before=0
off_first=0

ingame_play() {
  local try on_before
  wait_line modmanager "manager enabled" 180 || true
  wait_line freecam "freecam linked" 120 || true
  wait_line loader 'top screen name .*hud_screen' 120 || return 0
  sleep 5
  alive || return 0
  wait_line freecam "camera watch kind=first_person" 30 || true
  echo "--- flight on (F3+P)"
  for try in 1 2 3; do
    alive || break
    post_chord "114,80"
    wait_line freecam "freecam on free_camera=set" 8 && break
  done
  echo "--- hold W for 1 s"
  post_key 87 down
  sleep 1
  post_key 87 up
  wait_line freecam "flight moved distance=" 10 || true
  wait_line freecam "camera pose applied frames=[1-9]" 15 || true
  echo "--- path markers (Ctrl+B twice)"
  post_chord "17,66"
  sleep 1
  post_chord "17,66"
  wait_line freecam "path point added count=2" 10 || true
  wait_line freecam "markers applied delivered=[1-9]" 15 || true
  wait_line freecam "look-at ray answered hit=" 10 || true
  echo "--- flight off (F3+P): the state is checked before each toggle"
  off_before=$(count_lines freecam "freecam off free_camera=released")
  post_chord "114,80"
  wait_line freecam "freecam off free_camera=released" 10 "$off_before" || true
  off_first=$(count_lines freecam "freecam off free_camera=released")
  echo "--- flight on again, then a focus loss"
  on_before=$(count_lines freecam "freecam on free_camera=set")
  post_chord "114,80"
  wait_line freecam "freecam on free_camera=set" 8 "$on_before" || true
  post_key 87 down
  sleep 1
  # the background hand-back already left the game unfocused; a posted gain first makes the posted loss a change
  post_focus gain
  sleep 1
  post_focus loss
  wait_line freecam "flight keys cleared reason=focus_lost" 10 || true
  post_key 87 up
  echo "--- flight off again (F3+P)"
  post_chord "114,80"
  wait_line freecam "freecam off free_camera=released" 10 "$off_first" || true
  sleep 1
  shot after
}

ingame_check() {
  local log bad
  check freecam "freecam linked" "link"
  check loader 'event offered .*"camera\.setup"' "event offered camera.setup"
  check loader 'event offered .*"camera\.instruction_received"' "event offered camera.instruction_received"
  check loader 'camera setup thread.*game[=":]*true' "camera setup thread game=true"
  check freecam "camera watch kind=first_person" "camera watch (first_person)"
  check freecam "freecam on free_camera=set" "F3+P: flight on"
  check freecam "flight moved distance=(1\.[0-9]*[1-9][0-9]*|[2-9][0-9.]*|[1-9][0-9]+)" "W held: flight moved above 1"
  check freecam "camera pose applied frames=[1-9]" "camera pose applied (frames above 0)"
  check freecam "path point added count=2" "Ctrl+B twice: two path points"
  check freecam "markers applied delivered=[1-9]" "markers applied (delivered above 0)"
  info "look-at" "$(run_lines freecam | grep -m 1 -E 'look-at ray answered hit=' || true)"
  info "screenshot (attended)" "freecam has no screenshot bind; the playback bar Screenshot button is a mouse row ($(count_lines freecam 'screenshot written ok=1') seen)"
  info "server camera (attended)" "the flight lease blocks the chat keys, so a posted /camera command cannot be sent while flying ($(count_lines freecam 'flight stopped reason=server_camera') seen)"
  check freecam "flight keys cleared reason=focus_lost" "focus loss: flight keys cleared"
  check freecam "freecam off free_camera=released" "F3+P: flight off twice" $(( off_before + 2 ))
  for log in loader modmanager freecam; do
    bad=$(count_lines "$log" "event not available|area not available|loader too old|panic")
    if [ "$bad" -eq 0 ]; then ok "no unavailable, too-old or panic line in the $log log"; else fail "$bad unavailable, too-old or panic lines in the $log log" "$log log"; fi
  done
  [ -f "$out_dir/after.png" ] && info "screenshot" "$out_dir/after.png"
  return 0
}
