# What the two scripts of the start share: messages for a person, and the stop.
state=/run/anima-drives
mkdir -p "$state"

say() { echo "<6>anima-drives: $*" >/dev/kmsg; }
show() { # for a person: above the console log level, and not behind the splash screen
  if command -v plymouth >/dev/null; then plymouth quit 2>/dev/null || true; fi
  echo "<2>anima-drives: $*" >/dev/kmsg
}
stopped() { # reason message
  echo "stopped $1" >"$state/state"
  show "stopped: $2"
  # The loader counts the starts of a new version. After two of them it uses the previous one.
  if [ -e /sys/firmware/efi/efivars/LoaderBootCountPath-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f ]; then
    show "This was a try of a new version. The computer restarts in 60 seconds."
    sleep 60
    systemctl --no-block reboot
  fi
}
